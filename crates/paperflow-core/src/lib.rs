//! Reusable PDF-to-Markdown engine with modular layout, table, and image stages.

mod assets;
mod extract;
mod layout;
mod model;
mod render;
mod warnings;

pub use extract::extract_document;
pub use model::{
    AssetSummary, BoundingBox, Conversion, ConversionError, ConversionOptions, ConversionReport,
    ConversionWarning, Document, DocumentPage, HeadingLevel, ImageAsset, TableCell, TableData,
    TextBlock, TextLine, TextSpan, WarningCode,
};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Preserve the original compact API. Detailed warnings and assets are discarded.
pub fn convert_pdf(pdf_bytes: &[u8]) -> Result<Conversion, ConversionError> {
    let report = convert_pdf_with_options(pdf_bytes, &ConversionOptions::default())?;
    Ok(Conversion {
        markdown: report.markdown,
        page_count: report.page_count,
    })
}

/// Convert a PDF with optional image extraction and detailed diagnostics.
pub fn convert_pdf_with_options(
    pdf_bytes: &[u8],
    options: &ConversionOptions,
) -> Result<ConversionReport, ConversionError> {
    let mut extracted = extract::extract_document_with_options(pdf_bytes, options)?;
    merge_cross_page_paragraphs(&mut extracted.pages);
    let page_specs: Vec<_> = extracted
        .pages
        .iter()
        .map(|page| {
            (
                page.document.page_number,
                page.page_height,
                page.document.blocks.clone(),
            )
        })
        .collect();
    let repeated = warnings::repeated_regions(&page_specs);
    let mut warnings = Vec::new();
    let mut assets = Vec::new();
    let mut page_markdown = Vec::new();

    for extracted_page in extracted.pages {
        let page_number = extracted_page.document.page_number;
        if warnings::has_ambiguous_reading_order(
            &extracted_page.document.blocks,
            extracted_page.page_width,
        ) {
            warnings.push(warnings::warning(
                WarningCode::AmbiguousReadingOrder,
                Some(page_number),
                "Adjacent text regions have insufficient geometric separation; reading order may be ambiguous.",
            ));
        }
        let mut tables = extracted_page.tables;
        let mut images = extracted_page.images;
        let mut caption_indices = Vec::new();
        for image in &mut images {
            if let Some((index, caption)) =
                layout::captions::associate_caption(image.bbox, &extracted_page.document.blocks)
            {
                image.caption = Some(caption);
                caption_indices.push(index);
            } else if warnings::has_uncertain_caption(image.bbox, &extracted_page.document.blocks) {
                warnings.push(warnings::warning(
                    WarningCode::CaptionUncertain,
                    Some(page_number),
                    "A nearby image caption was found but did not have a strong Figure/Fig. label.",
                ));
            }
        }
        for table in &mut tables {
            if let Some((index, caption)) =
                layout::captions::associate_caption(table.bbox, &extracted_page.document.blocks)
            {
                table.caption = Some(caption);
                caption_indices.push(index);
            } else if warnings::has_uncertain_caption(table.bbox, &extracted_page.document.blocks) {
                warnings.push(warnings::warning(
                    WarningCode::CaptionUncertain,
                    Some(page_number),
                    "A nearby table caption was found but did not have a strong Table label.",
                ));
            }
        }

        enum Element<'a> {
            Block(&'a TextBlock),
            Table(&'a TableData),
            Image(&'a ImageAsset),
        }
        let mut elements: Vec<(usize, f64, f64, Element<'_>)> = Vec::new();
        for (index, block) in extracted_page.document.blocks.iter().enumerate() {
            if caption_indices.contains(&index)
                || warnings::is_repeated_region(block, extracted_page.page_height, &repeated)
            {
                continue;
            }
            if tables
                .iter()
                .any(|table| layout::tables::overlaps(block.bbox, table.bbox))
            {
                continue;
            }
            elements.push((index, block.bbox.y0, block.bbox.x0, Element::Block(block)));
        }
        let insertion_index = |y0: f64| {
            extracted_page
                .document
                .blocks
                .iter()
                .position(|block| block.bbox.y0 >= y0)
                .unwrap_or(extracted_page.document.blocks.len())
        };
        elements.extend(tables.iter().map(|table| {
            (
                insertion_index(table.bbox.y0),
                table.bbox.y0,
                table.bbox.x0,
                Element::Table(table),
            )
        }));
        elements.extend(images.iter().map(|image| {
            (
                insertion_index(image.bbox.y0),
                image.bbox.y0,
                image.bbox.x0,
                Element::Image(image),
            )
        }));
        elements.sort_by(|a, b| {
            a.0.cmp(&b.0)
                .then_with(|| a.1.total_cmp(&b.1))
                .then_with(|| a.2.total_cmp(&b.2))
        });

        let mut rendered = Vec::new();
        for (_, _, _, element) in elements {
            let value = match element {
                Element::Block(block) => render::render_block(block),
                Element::Table(table) => render::render_table(table, &mut warnings, page_number),
                Element::Image(image) => {
                    if let Some(output) = &options.asset_output {
                        if let Err(error) = assets::write_asset(image, output) {
                            warnings.push(warnings::warning(
                                WarningCode::AssetWriteFailed,
                                Some(page_number),
                                error.to_string(),
                            ));
                        }
                    }
                    assets.push(image.clone());
                    render::render_image(image)
                }
            };
            if !value.trim().is_empty() {
                rendered.push(value);
            }
        }
        if extracted_page.document.spans.is_empty() {
            warnings.push(warnings::warning(
                WarningCode::LikelyScannedPage,
                Some(page_number),
                if rendered.is_empty() {
                    "No searchable text or embedded image was extracted from this page."
                } else {
                    "No searchable text was extracted; page content may be scanned or image-only."
                },
            ));
        }
        page_markdown.push(rendered.join("\n\n"));
    }

    Ok(ConversionReport {
        markdown: page_markdown.join("\n\n---\n\n"),
        page_count: page_markdown.len(),
        warnings,
        assets: render::summarize_assets(&assets),
        asset_files: assets,
    })
}

fn merge_cross_page_paragraphs(pages: &mut [extract::ExtractedPage]) {
    for index in 0..pages.len().saturating_sub(1) {
        let (current_pages, next_pages) = pages.split_at_mut(index + 1);
        let current = &mut current_pages[index];
        let next = &mut next_pages[0];
        let Some(previous) = current.document.blocks.last_mut() else {
            continue;
        };
        let Some(first) = next.document.blocks.first() else {
            continue;
        };
        if previous.heading.is_some()
            || first.heading.is_some()
            || previous.bbox.y1 < current.page_height * 0.90
            || first.bbox.y0 > next.page_height * 0.10
            || (previous.bbox.x0 - first.bbox.x0).abs() > 24.0
            || !continues_text(&previous.text, &first.text)
        {
            continue;
        }
        let first = next.document.blocks.remove(0);
        if ends_hyphenated_word(&previous.text) {
            previous.text.pop();
            if previous.text.ends_with('\u{00ad}') {
                previous.text.pop();
            }
        } else {
            previous.text.push(' ');
        }
        previous.text.push_str(&first.text);
        previous.bbox = previous.bbox.union(first.bbox);
        previous.lines.extend(first.lines);
    }
}

fn continues_text(previous: &str, next: &str) -> bool {
    let previous = previous.trim_end();
    let next = next.trim_start();
    if previous.is_empty() || next.is_empty() || previous.ends_with(['.', '!', '?', ';', ':']) {
        return false;
    }
    next.chars().next().is_some_and(|character| {
        character.is_lowercase()
            || character.is_numeric()
            || matches!(character, '(' | '[' | ',' | ';')
    }) || ends_hyphenated_word(previous)
}

fn ends_hyphenated_word(text: &str) -> bool {
    let mut chars = text.chars().rev();
    matches!(chars.next(), Some('-') | Some('\u{00ad}'))
        && chars
            .next()
            .is_some_and(|character| character.is_alphabetic())
}

#[cfg(test)]
mod layout_tests {
    use super::*;
    fn span(text: &str, x0: f64, x1: f64, y: f64) -> TextSpan {
        TextSpan {
            text: text.into(),
            bbox: BoundingBox {
                x0,
                y0: y,
                x1,
                y1: y + 8.0,
            },
            font_name: "Test-Regular".into(),
            font_size: 10.0,
            bold: false,
            italic: false,
        }
    }
    #[test]
    fn glyph_gaps_do_not_become_spaces_but_word_gaps_do() {
        let spans = vec![
            span("H", 0.0, 5.0, 0.0),
            span("i", 5.4, 7.0, 0.0),
            span("there", 10.0, 30.0, 0.0),
        ];
        let lines = layout::group_spans_into_lines(&spans, 100.0);
        assert_eq!(lines[0].text, "Hi there");
    }
    #[test]
    fn two_columns_are_grouped_and_read_left_before_right() {
        let lines = vec![
            TextLine {
                text: "left one".into(),
                bbox: BoundingBox {
                    x0: 0.0,
                    y0: 0.0,
                    x1: 40.0,
                    y1: 8.0,
                },
                spans: vec![span("left", 0.0, 20.0, 0.0)],
            },
            TextLine {
                text: "right one".into(),
                bbox: BoundingBox {
                    x0: 60.0,
                    y0: 0.0,
                    x1: 100.0,
                    y1: 8.0,
                },
                spans: vec![span("right", 60.0, 80.0, 0.0)],
            },
            TextLine {
                text: "left two".into(),
                bbox: BoundingBox {
                    x0: 0.0,
                    y0: 12.0,
                    x1: 40.0,
                    y1: 20.0,
                },
                spans: vec![span("left", 0.0, 20.0, 12.0)],
            },
            TextLine {
                text: "right two".into(),
                bbox: BoundingBox {
                    x0: 60.0,
                    y0: 12.0,
                    x1: 100.0,
                    y1: 20.0,
                },
                spans: vec![span("right", 60.0, 80.0, 12.0)],
            },
        ];
        let blocks = layout::build_page_blocks(lines, 100.0, Some(10.0), Some("serif"));
        assert!(blocks[0].text.contains("left one"));
        assert!(blocks[0].text.contains("left two"));
        assert!(blocks[1].text.contains("right one"));
        assert!(blocks[1].text.contains("right two"));
    }
}
