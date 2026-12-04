//! Reusable PDF-to-Markdown conversion engine.
//!
//! PDF extraction produces a backend-independent document model. Layout
//! analysis groups positioned glyphs into lines and blocks before Markdown
//! rendering, keeping interpretation separate from the parser backend.

use pdfplumber::Pdf;
use std::fmt;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoundingBox {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
}

impl BoundingBox {
    fn union(self, other: Self) -> Self {
        Self {
            x0: self.x0.min(other.x0),
            y0: self.y0.min(other.y0),
            x1: self.x1.max(other.x1),
            y1: self.y1.max(other.y1),
        }
    }

    fn center_y(self) -> f64 {
        (self.y0 + self.y1) / 2.0
    }

    fn width(self) -> f64 {
        (self.x1 - self.x0).max(0.0)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TextSpan {
    pub text: String,
    pub bbox: BoundingBox,
    pub font_name: String,
    pub font_size: f64,
    pub bold: bool,
    pub italic: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TextLine {
    pub text: String,
    pub bbox: BoundingBox,
    pub spans: Vec<TextSpan>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeadingLevel {
    H1,
    H2,
    H3,
}

impl HeadingLevel {
    fn markdown(self) -> &'static str {
        match self {
            Self::H1 => "#",
            Self::H2 => "##",
            Self::H3 => "###",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TextBlock {
    pub text: String,
    pub bbox: BoundingBox,
    pub lines: Vec<TextLine>,
    pub heading: Option<HeadingLevel>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DocumentPage {
    pub page_number: usize,
    pub spans: Vec<TextSpan>,
    pub lines: Vec<TextLine>,
    pub blocks: Vec<TextBlock>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Document {
    pub pages: Vec<DocumentPage>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conversion {
    pub markdown: String,
    pub page_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConversionError {
    message: String,
}

impl ConversionError {
    fn from_backend(error: impl fmt::Display) -> Self {
        Self {
            message: error.to_string(),
        }
    }
}

impl fmt::Display for ConversionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "PDF conversion failed: {}", self.message)
    }
}

impl std::error::Error for ConversionError {}

/// Parse a PDF into PaperFlow's backend-independent, geometry-aware model.
pub fn extract_document(pdf_bytes: &[u8]) -> Result<Document, ConversionError> {
    let pdf = Pdf::open_bytes(pdf_bytes, None).map_err(ConversionError::from_backend)?;
    let mut pages = Vec::new();

    for (index, page_result) in pdf.pages().into_iter().enumerate() {
        let page = page_result.map_err(ConversionError::from_backend)?;
        let spans: Vec<TextSpan> = page
            .chars()
            .iter()
            .filter(|ch| !ch.text.trim().is_empty())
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

        let lines = group_spans_into_lines(&spans);
        let mut blocks = group_lines_into_blocks(lines.clone());
        infer_headings(&mut blocks);
        order_reading_blocks(&mut blocks);

        pages.push(DocumentPage {
            page_number: index + 1,
            spans,
            lines,
            blocks,
        });
    }

    Ok(Document { pages })
}

/// Convert a searchable PDF into Markdown using geometry and typography.
pub fn convert_pdf(pdf_bytes: &[u8]) -> Result<Conversion, ConversionError> {
    let document = extract_document(pdf_bytes)?;
    let page_count = document.pages.len();
    let page_markdown: Vec<String> = document
        .pages
        .iter()
        .map(|page| {
            page.blocks
                .iter()
                .filter_map(|block| {
                    let text = block.text.trim();
                    if text.is_empty() {
                        return None;
                    }
                    Some(match block.heading {
                        Some(level) => format!("{} {}", level.markdown(), text),
                        None => text.to_owned(),
                    })
                })
                .collect::<Vec<_>>()
                .join("\n\n")
        })
        .collect();

    Ok(Conversion {
        markdown: page_markdown.join("\n\n---\n\n"),
        page_count,
    })
}

fn group_spans_into_lines(spans: &[TextSpan]) -> Vec<TextLine> {
    let mut sorted = spans.to_vec();
    sorted.sort_by(|a, b| {
        a.bbox
            .center_y()
            .total_cmp(&b.bbox.center_y())
            .then_with(|| a.bbox.x0.total_cmp(&b.bbox.x0))
    });

    let mut rows: Vec<Vec<TextSpan>> = Vec::new();
    for span in sorted {
        let tolerance = (span.font_size * 0.45).max(2.0);
        let row_index = rows.iter().position(|row| {
            let center =
                row.iter().map(|item| item.bbox.center_y()).sum::<f64>() / row.len() as f64;
            (center - span.bbox.center_y()).abs() <= tolerance
        });

        if let Some(index) = row_index {
            rows[index].push(span);
        } else {
            rows.push(vec![span]);
        }
    }

    let mut lines = Vec::new();
    for mut row in rows {
        row.sort_by(|a, b| a.bbox.x0.total_cmp(&b.bbox.x0));
        let mut line_spans: Vec<TextSpan> = Vec::new();

        for span in row {
            if let Some(last) = line_spans.last_mut() {
                let gap = span.bbox.x0 - last.bbox.x1;
                let same_style = last.font_name == span.font_name
                    && (last.font_size - span.font_size).abs() < 0.2
                    && last.bold == span.bold
                    && last.italic == span.italic;

                if same_style && gap <= span.font_size.max(1.0) * 1.5 {
                    if gap > span.font_size.max(1.0) * 0.22 && !last.text.ends_with(' ') {
                        last.text.push(' ');
                    }
                    last.text.push_str(&span.text);
                    last.bbox = last.bbox.union(span.bbox);
                    continue;
                }
            }
            line_spans.push(span);
        }

        let Some(first) = line_spans.first() else {
            continue;
        };
        let bbox = line_spans
            .iter()
            .skip(1)
            .fold(first.bbox, |acc, span| acc.union(span.bbox));
        let mut text = String::new();
        let mut previous_right: Option<f64> = None;

        for span in &line_spans {
            if let Some(right) = previous_right {
                if span.bbox.x0 - right > 0.0 && !text.ends_with(' ') {
                    text.push(' ');
                }
            }
            text.push_str(&span.text);
            previous_right = Some(span.bbox.x1);
        }

        lines.push(TextLine {
            text: text.trim().to_owned(),
            bbox,
            spans: line_spans,
        });
    }

    lines.sort_by(|a, b| {
        a.bbox
            .y0
            .total_cmp(&b.bbox.y0)
            .then_with(|| a.bbox.x0.total_cmp(&b.bbox.x0))
    });
    lines
}

fn group_lines_into_blocks(lines: Vec<TextLine>) -> Vec<TextBlock> {
    let mut blocks: Vec<TextBlock> = Vec::new();

    for line in lines {
        let append = blocks.last().is_some_and(|block| {
            let previous = block.lines.last().expect("blocks always contain a line");
            let vertical_gap = line.bbox.y0 - previous.bbox.y1;
            let aligned = (line.bbox.x0 - previous.bbox.x0).abs() < 28.0;
            let previous_size = previous
                .spans
                .iter()
                .map(|span| span.font_size)
                .sum::<f64>()
                / previous.spans.len().max(1) as f64;
            let current_size = line.spans.iter().map(|span| span.font_size).sum::<f64>()
                / line.spans.len().max(1) as f64;
            let same_scale =
                (previous_size - current_size).abs() <= previous_size.max(current_size) * 0.22;

            vertical_gap >= -2.0
                && vertical_gap <= 1.8 * current_size.max(10.0)
                && aligned
                && same_scale
        });

        if append {
            let block = blocks.last_mut().expect("block exists");
            block.text.push(' ');
            block.text.push_str(&line.text);
            block.bbox = block.bbox.union(line.bbox);
            block.lines.push(line);
        } else {
            blocks.push(TextBlock {
                text: line.text.clone(),
                bbox: line.bbox,
                lines: vec![line],
                heading: None,
            });
        }
    }

    blocks
}

fn infer_headings(blocks: &mut [TextBlock]) {
    let mut sizes: Vec<f64> = blocks
        .iter()
        .flat_map(|block| {
            block
                .lines
                .iter()
                .flat_map(|line| line.spans.iter().map(|span| span.font_size))
        })
        .filter(|size| *size > 0.0)
        .collect();

    if sizes.is_empty() {
        return;
    }
    sizes.sort_by(f64::total_cmp);
    let body_size = sizes[sizes.len() / 2];

    for block in blocks {
        let spans: Vec<&TextSpan> = block
            .lines
            .iter()
            .flat_map(|line| line.spans.iter())
            .collect();
        if spans.is_empty() || block.text.chars().count() > 120 || block.lines.len() > 2 {
            continue;
        }

        let average_size =
            spans.iter().map(|span| span.font_size).sum::<f64>() / spans.len() as f64;
        let bold_ratio = spans.iter().filter(|span| span.bold).count() as f64 / spans.len() as f64;
        if average_size < body_size * 1.12 {
            continue;
        }

        block.heading = Some(if average_size >= body_size * 1.65 {
            HeadingLevel::H1
        } else if average_size >= body_size * 1.35 || bold_ratio > 0.8 {
            HeadingLevel::H2
        } else {
            HeadingLevel::H3
        });
    }
}

/// Order the common two-column case by column, using wide blocks as region
/// boundaries so a full-width heading remains before the columns beneath it.
fn order_reading_blocks(blocks: &mut [TextBlock]) {
    if blocks.len() < 3 {
        return;
    }

    let min_x = blocks
        .iter()
        .map(|block| block.bbox.x0)
        .fold(f64::INFINITY, f64::min);
    let max_x = blocks
        .iter()
        .map(|block| block.bbox.x1)
        .fold(f64::NEG_INFINITY, f64::max);
    let page_width = max_x - min_x;
    if page_width <= 0.0 {
        return;
    }

    let wide_threshold = page_width * 0.68;
    let mut vertically_sorted = blocks.to_vec();
    vertically_sorted.sort_by(|a, b| a.bbox.y0.total_cmp(&b.bbox.y0));

    let mut ordered = Vec::with_capacity(blocks.len());
    let mut region: Vec<TextBlock> = Vec::new();

    for block in vertically_sorted {
        if block.bbox.width() >= wide_threshold {
            flush_column_region(&mut region, &mut ordered, min_x, page_width);
            ordered.push(block);
        } else {
            region.push(block);
        }
    }
    flush_column_region(&mut region, &mut ordered, min_x, page_width);

    for (target, item) in blocks.iter_mut().zip(ordered) {
        *target = item;
    }
}

fn flush_column_region(
    region: &mut Vec<TextBlock>,
    ordered: &mut Vec<TextBlock>,
    min_x: f64,
    page_width: f64,
) {
    region.sort_by(|a, b| {
        let a_column = if a.bbox.x0 >= min_x + page_width / 2.0 {
            1
        } else {
            0
        };
        let b_column = if b.bbox.x0 >= min_x + page_width / 2.0 {
            1
        } else {
            0
        };
        a_column
            .cmp(&b_column)
            .then_with(|| a.bbox.y0.total_cmp(&b.bbox.y0))
    });
    ordered.append(region);
}
