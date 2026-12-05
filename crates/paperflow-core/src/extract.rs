use crate::assets::safe_prefix;
use crate::layout::headings::{document_body_family, document_body_size};
use crate::layout::tables::normalize_table;
use crate::layout::{build_page_blocks_from_spans, group_spans_into_lines};
use crate::model::{
    BoundingBox, ConversionError, ConversionOptions, Document, DocumentPage, ImageAsset, TableData,
    TextSpan,
};
use pdfplumber::{ExtractOptions, Pdf, TableSettings};

pub(crate) struct ExtractedPage {
    pub document: DocumentPage,
    pub page_width: f64,
    pub page_height: f64,
    pub tables: Vec<TableData>,
    pub images: Vec<ImageAsset>,
}

pub(crate) struct ExtractedDocument {
    pub pages: Vec<ExtractedPage>,
}

pub fn extract_document(pdf_bytes: &[u8]) -> Result<Document, ConversionError> {
    let extracted = extract_document_with_options(pdf_bytes, &ConversionOptions::default())?;
    Ok(Document {
        pages: extracted
            .pages
            .into_iter()
            .map(|page| page.document)
            .collect(),
    })
}

pub(crate) fn extract_document_with_options(
    pdf_bytes: &[u8],
    options: &ConversionOptions,
) -> Result<ExtractedDocument, ConversionError> {
    let extract_options = ExtractOptions {
        extract_image_data: options.extract_images,
        max_total_image_bytes: Some(options.max_image_bytes),
        ..ExtractOptions::default()
    };
    let pdf =
        Pdf::open_bytes(pdf_bytes, Some(extract_options)).map_err(ConversionError::from_backend)?;
    let mut extracted = Vec::new();
    let mut all_spans = Vec::new();

    for (index, page_result) in pdf.pages().into_iter().enumerate() {
        let page = page_result.map_err(ConversionError::from_backend)?;
        let page_width = page.width();
        let page_height = page.height();
        let spans: Vec<TextSpan> = page
            .chars()
            .iter()
            .filter(|ch| !ch.text.is_empty())
            .map(|ch| {
                let font_lower = ch.fontname.to_ascii_lowercase();
                TextSpan {
                    text: ch.text.clone(),
                    bbox: BoundingBox {
                        x0: ch.bbox.x0,
                        y0: ch.bbox.top,
                        x1: ch.bbox.x1,
                        y1: ch.bbox.bottom,
                    },
                    font_name: ch.fontname.clone(),
                    font_size: ch.size,
                    bold: font_lower.contains("bold")
                        || font_lower.contains("black")
                        || font_lower.contains("semibold"),
                    italic: font_lower.contains("italic") || font_lower.contains("oblique"),
                }
            })
            .collect();
        let spans = deduplicate_overprinted_spans(spans);
        all_spans.extend(spans.iter().cloned());
        let lines = group_spans_into_lines(&spans, page_width);
        let tables = page
            .find_tables(&TableSettings::default())
            .into_iter()
            .filter_map(|table| {
                let rows = table
                    .rows
                    .into_iter()
                    .map(|row| {
                        row.into_iter()
                            .map(|cell| {
                                (
                                    cell.text,
                                    Some(BoundingBox {
                                        x0: cell.bbox.x0,
                                        y0: cell.bbox.top,
                                        x1: cell.bbox.x1,
                                        y1: cell.bbox.bottom,
                                    }),
                                )
                            })
                            .collect()
                    })
                    .collect::<Vec<_>>();
                let data = normalize_table(
                    BoundingBox {
                        x0: table.bbox.x0,
                        y0: table.bbox.top,
                        x1: table.bbox.x1,
                        y1: table.bbox.bottom,
                    },
                    rows,
                );
                (data.rows.len() >= 2 && data.rows.iter().map(Vec::len).max().unwrap_or(0) >= 2)
                    .then_some(data)
            })
            .collect();
        let images = if options.extract_images {
            let prefix = safe_prefix(&options.asset_prefix);
            page.images()
                .iter()
                .enumerate()
                .filter_map(|(image_index, image)| {
                    let data = image.data.clone()?;
                    if data.len() > options.max_image_bytes {
                        return None;
                    }
                    let extension = image
                        .filter
                        .map(|filter| filter.extension().to_owned())
                        .or_else(|| {
                            image.mime_type.as_deref().map(|mime| {
                                if mime.contains("jpeg") {
                                    "jpg".to_owned()
                                } else {
                                    "bin".to_owned()
                                }
                            })
                        })
                        .unwrap_or_else(|| "bin".to_owned());
                    let relative_path = if prefix.is_empty() {
                        format!(
                            "page-{:<03}-image-{:<03}.{}",
                            index + 1,
                            image_index + 1,
                            extension
                        )
                    } else {
                        format!(
                            "{}/page-{:<03}-image-{:<03}.{}",
                            prefix,
                            index + 1,
                            image_index + 1,
                            extension
                        )
                    };
                    Some(ImageAsset {
                        page_number: index + 1,
                        bbox: BoundingBox {
                            x0: image.x0,
                            y0: image.top,
                            x1: image.x1,
                            y1: image.bottom,
                        },
                        relative_path,
                        mime_type: image
                            .mime_type
                            .clone()
                            .unwrap_or_else(|| "application/octet-stream".into()),
                        data,
                        caption: None,
                    })
                })
                .collect()
        } else {
            Vec::new()
        };
        extracted.push((
            index + 1,
            spans,
            lines,
            page_width,
            page_height,
            tables,
            images,
        ));
    }

    let body_size = document_body_size(&all_spans);
    let body_family = document_body_family(&all_spans);
    let pages = extracted
        .into_iter()
        .map(
            |(page_number, spans, lines, page_width, page_height, tables, images)| {
                let blocks = build_page_blocks_from_spans(
                    &spans,
                    page_width,
                    body_size,
                    body_family.as_deref(),
                );
                ExtractedPage {
                    document: DocumentPage {
                        page_number,
                        spans,
                        lines,
                        blocks,
                    },
                    page_width,
                    page_height,
                    tables,
                    images,
                }
            },
        )
        .collect();
    Ok(ExtractedDocument { pages })
}

fn deduplicate_overprinted_spans(mut spans: Vec<TextSpan>) -> Vec<TextSpan> {
    spans.sort_by(|a, b| {
        a.bbox
            .y0
            .total_cmp(&b.bbox.y0)
            .then_with(|| a.bbox.x0.total_cmp(&b.bbox.x0))
            .then_with(|| a.text.cmp(&b.text))
    });
    let mut kept: Vec<TextSpan> = Vec::with_capacity(spans.len());
    'candidate: for span in spans {
        let search_distance = span.bbox.height().max(span.font_size).max(1.0) * 1.5;
        for prior in kept
            .iter_mut()
            .rev()
            .take_while(|prior| span.bbox.y0 - prior.bbox.y1 <= search_distance)
        {
            if prior.text != span.text
                || (prior.font_size - span.font_size).abs()
                    > prior.font_size.max(span.font_size).max(1.0) * 0.12
            {
                continue;
            }
            let intersection = (prior.bbox.x1.min(span.bbox.x1) - prior.bbox.x0.max(span.bbox.x0))
                .max(0.0)
                * (prior.bbox.y1.min(span.bbox.y1) - prior.bbox.y0.max(span.bbox.y0)).max(0.0);
            let smaller = prior.bbox.area().min(span.bbox.area());
            if smaller > 0.0 && intersection / smaller >= 0.82 {
                prior.bold |= span.bold;
                prior.italic |= span.italic;
                continue 'candidate;
            }
        }
        kept.push(span);
    }
    kept
}
