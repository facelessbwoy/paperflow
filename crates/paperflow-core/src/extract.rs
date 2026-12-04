use pdfplumber::Pdf;
use crate::layout::{build_page_blocks_from_spans, group_spans_into_lines};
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

        let spans = deduplicate_overprinted_spans(spans);
        all_spans.extend(spans.iter().cloned());
        let lines = group_spans_into_lines(&spans, page_width);
        extracted.push((index + 1, spans, lines, page_width));
    }

    let body_size = document_body_size(&all_spans);
    let body_family = document_body_family(&all_spans);
    let pages = extracted.into_iter().map(|(page_number, spans, lines, page_width)| {
        let blocks = build_page_blocks_from_spans(&spans, page_width, body_size, body_family.as_deref());
        DocumentPage { page_number, spans, lines, blocks }
    }).collect();

    Ok(Document { pages })
}

/// Remove only near-identical glyph overlays (commonly faux-bold PDF text).
/// Same-character neighbors are preserved unless their boxes almost coincide.
fn deduplicate_overprinted_spans(mut spans: Vec<TextSpan>) -> Vec<TextSpan> {
    spans.sort_by(|a, b| a.bbox.y0.total_cmp(&b.bbox.y0)
        .then_with(|| a.bbox.x0.total_cmp(&b.bbox.x0))
        .then_with(|| a.text.cmp(&b.text)));
    let mut kept: Vec<TextSpan> = Vec::with_capacity(spans.len());
    'candidate: for span in spans {
        for prior in kept.iter_mut().rev().take(12) {
            if prior.text != span.text || (prior.font_size - span.font_size).abs()
                > prior.font_size.max(span.font_size).max(1.0) * 0.12 { continue; }
            let intersection = (prior.bbox.x1.min(span.bbox.x1) - prior.bbox.x0.max(span.bbox.x0)).max(0.0)
                * (prior.bbox.y1.min(span.bbox.y1) - prior.bbox.y0.max(span.bbox.y0)).max(0.0);
            let area_a = prior.bbox.width() * (prior.bbox.y1 - prior.bbox.y0).max(0.0);
            let area_b = span.bbox.width() * (span.bbox.y1 - span.bbox.y0).max(0.0);
            let smaller = area_a.min(area_b);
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
