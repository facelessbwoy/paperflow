//! Reusable PDF-to-Markdown conversion engine.
//!
//! PDF parsing, layout reconstruction, and Markdown rendering are separated
//! into small modules so each stage can evolve and be tested independently.

mod extract;
mod layout;
mod model;

pub use extract::extract_document;
pub use model::{
    BoundingBox, Conversion, ConversionError, Document, DocumentPage, HeadingLevel,
    TextBlock, TextLine, TextSpan,
};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Convert a searchable PDF into Markdown using geometry and typography.
pub fn convert_pdf(pdf_bytes: &[u8]) -> Result<Conversion, ConversionError> {
    let document = extract_document(pdf_bytes)?;
    let page_count = document.pages.len();
    let page_markdown = document.pages.iter().map(|page| {
        page.blocks.iter().filter_map(|block| {
            let text = block.text.trim();
            if text.is_empty() { return None; }
            Some(render_block_markdown(block))
        }).collect::<Vec<_>>().join("\n\n")
    }).collect::<Vec<_>>();

    Ok(Conversion {
        markdown: page_markdown.join("\n\n---\n\n"),
        page_count,
    })
}

#[cfg(test)]
mod layout_tests {
    use super::*;

    fn span(text: &str, x0: f64, x1: f64, y: f64) -> TextSpan {
        TextSpan {
            text: text.into(),
            bbox: BoundingBox { x0, y0: y, x1, y1: y + 8.0 },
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
            TextLine { text: "left one".into(), bbox: BoundingBox { x0: 0.0, y0: 0.0, x1: 40.0, y1: 8.0 }, spans: vec![span("left", 0.0, 20.0, 0.0)] },
            TextLine { text: "right one".into(), bbox: BoundingBox { x0: 60.0, y0: 0.0, x1: 100.0, y1: 8.0 }, spans: vec![span("right", 60.0, 80.0, 0.0)] },
            TextLine { text: "left two".into(), bbox: BoundingBox { x0: 0.0, y0: 12.0, x1: 40.0, y1: 20.0 }, spans: vec![span("left", 0.0, 20.0, 12.0)] },
            TextLine { text: "right two".into(), bbox: BoundingBox { x0: 60.0, y0: 12.0, x1: 100.0, y1: 20.0 }, spans: vec![span("right", 60.0, 80.0, 12.0)] },
        ];
        let blocks = layout::build_page_blocks(lines, 100.0, Some(10.0), Some("serif"));
        assert!(blocks[0].text.contains("left one"));
        assert!(blocks[0].text.contains("left two"));
        assert!(blocks[1].text.contains("right one"));
        assert!(blocks[1].text.contains("right two"));
    }
}

/// Preserve bold lead-in labels as inline Markdown rather than promoting them
/// to standalone headings (for example, "New capital:").
fn render_block_markdown(block: &TextBlock) -> String {
    let text = block.text.trim();
    if let Some(first_line) = block.lines.first() {
        let mut label = String::new();
        let mut consumed = 0usize;
        let mut saw_bold = false;
        for span in &first_line.spans {
            if span.bold {
                saw_bold = true;
                label.push_str(&span.text);
                consumed += span.text.chars().count();
            } else if saw_bold {
                break;
            } else if !span.text.chars().all(char::is_whitespace) {
                break;
            }
        }
        let label = label.trim();
        if label.ends_with(':') && label.split_whitespace().count() <= 5 {
            let remainder = text.chars().skip(consumed).collect::<String>();
            let remainder = remainder.trim_start();
            return if remainder.is_empty() {
                format!("**{}**", label)
            } else {
                format!("**{}** {}", label, remainder)
            };
        }
    }
    match block.heading {
        Some(level) => format!("{} {}", level.markdown(), text),
        None => text.to_owned(),
    }
}
