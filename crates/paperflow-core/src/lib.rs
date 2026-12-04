//! Reusable PDF-to-Markdown conversion engine.
//!
//! The parser is isolated behind this crate's public conversion API so the
//! backend can be replaced without changing HTTP or frontend code.

use pdfplumber::{Pdf, TextOptions};
use std::fmt;

/// Version of the PaperFlow core crate.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// A first-pass conversion result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conversion {
    /// Markdown generated from the extracted page text.
    pub markdown: String,
    /// Number of pages read from the source PDF.
    pub page_count: usize,
}

/// Errors returned while opening or extracting a PDF.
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

/// Convert a searchable PDF byte slice into a Markdown document.
///
/// This first backend preserves extracted text and page boundaries. It does
/// not yet infer heading levels, tables, image placement, or OCR text.
pub fn convert_pdf(pdf_bytes: &[u8]) -> Result<Conversion, ConversionError> {
    let pdf = Pdf::open_bytes(pdf_bytes, None).map_err(ConversionError::from_backend)?;
    let mut page_texts = Vec::new();
    let mut page_count = 0;

    for page_result in pdf.pages() {
        page_count += 1;
        let page = page_result.map_err(ConversionError::from_backend)?;
        let text = page.extract_text(&TextOptions::default());
        let normalized = normalize_page_text(&text);
        if !normalized.is_empty() {
            page_texts.push(normalized);
        }
    }

    let markdown = page_texts.join("\n\n---\n\n");

    Ok(Conversion {
        markdown,
        page_count,
    })
}

fn normalize_page_text(text: &str) -> String {
    let mut lines = Vec::new();
    let mut previous_was_blank = true;

    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            if !previous_was_blank {
                lines.push("");
            }
            previous_was_blank = true;
        } else {
            lines.push(line);
            previous_was_blank = false;
        }
    }

    while lines.last() == Some(&"") {
        lines.pop();
    }

    lines.join("\n")
}
