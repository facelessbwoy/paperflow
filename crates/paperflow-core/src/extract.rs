use pdfplumber::Pdf;
use crate::layout::{build_page_blocks, group_spans_into_lines};
use crate::layout::headings::{document_body_family, document_body_size};
use crate::model::{BoundingBox, Document, DocumentPage, TextSpan, ConversionError};

/// Parse a PDF into a geometry-aware document model. Typography baselines are
/// calculated once across all pages before heading inference is applied.
pub fn extract_document(pdf_bytes: &[u8]) -> Result<Document, ConversionError> {
    let pdf = Pdf::open_bytes(pdf_bytes, None).map_err(ConversionError::from_backend)?;
    let mut extracted = Vec::new();
    let mut all_spans = Vec::new();

    for (index, page_result) in pdf.pages().into_iter().enumerate() {
        let page = page_result.map_err(ConversionError::from_backend)?;
        let page_width = page.width() as f64;
        // Keep real space characters: removing them forces layout code to
        // guess every word boundary and causes words to run together.
        let spans: Vec<TextSpan> = page.chars().iter()
            .filter(|ch| !ch.text.is_empty())
            .map(|ch| {
                let font_lower = ch.fontname.to_ascii_lowercase();
                TextSpan {
                    text: ch.text.clone(),
                    bbox: BoundingBox {
                        x0: ch.bbox.x0, y0: ch.bbox.top,
                        x1: ch.bbox.x1, y1: ch.bbox.bottom,
                    },
                    font_name: ch.fontname.clone(),
                    font_size: ch.size,
                    bold: font_lower.contains("bold") || font_lower.contains("black")
                        || font_lower.contains("semibold"),
                    italic: font_lower.contains("italic") || font_lower.contains("oblique"),
                }
            }).collect();

        all_spans.extend(spans.iter().cloned());
        let lines = group_spans_into_lines(&spans, page_width);
        extracted.push((index + 1, spans, lines, page_width));
    }

    let body_size = document_body_size(&all_spans);
    let body_family = document_body_family(&all_spans);
    let pages = extracted.into_iter().map(|(page_number, spans, lines, page_width)| {
        let blocks = build_page_blocks(lines.clone(), page_width, body_size, body_family.as_deref());
        DocumentPage { page_number, spans, lines, blocks }
    }).collect();

    Ok(Document { pages })
}
