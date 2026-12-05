use paperflow_core::{convert_pdf, convert_pdf_with_options, ConversionOptions};

#[test]
fn converts_searchable_pdf_to_markdown_text() {
    let bytes = include_bytes!("../../../tests/fixtures/layout-basic.pdf");
    let result = convert_pdf(bytes).expect("fixture should convert");

    assert_eq!(result.page_count, 1);
    assert!(result.markdown.contains("PaperFlow Fixture"));
    assert!(result.markdown.contains("ordinary body text"));
}

#[test]
fn preserves_page_boundaries_for_multi_page_documents() {
    let bytes = include_bytes!("../../../tests/fixtures/multipage.pdf");
    let result = convert_pdf(bytes).expect("fixture should convert");

    assert_eq!(result.page_count, 2);
    assert!(result.markdown.contains("Chapter One"));
    assert!(result.markdown.contains("Chapter Two"));
    assert!(result.markdown.contains("---"));
}

#[test]
fn rejects_non_pdf_input() {
    assert!(convert_pdf(b"not a PDF").is_err());
}

#[test]
fn exposes_positioned_spans_and_infers_typographic_headings() {
    let bytes = include_bytes!("../../../tests/fixtures/layout-basic.pdf");
    let document = paperflow_core::extract_document(bytes).expect("fixture should parse");
    let page = &document.pages[0];

    assert!(!page.spans.is_empty());
    assert!(page.spans.iter().all(|span| span.bbox.x1 >= span.bbox.x0));
    assert!(page.spans.iter().any(|span| span.font_size >= 20.0));
    assert!(page.blocks.iter().any(|block| block.heading.is_some()));
}

#[test]
fn markdown_uses_inferred_heading_markers() {
    let bytes = include_bytes!("../../../tests/fixtures/layout-basic.pdf");
    let result = convert_pdf(bytes).expect("fixture should convert");

    assert!(result.markdown.lines().any(|line| line.starts_with("# ") || line.starts_with("## ") || line.starts_with("### ")));
}

#[test]
fn detailed_report_preserves_markdown_and_exposes_diagnostics() {
    let bytes = include_bytes!("../../../tests/fixtures/layout-basic.pdf");
    let report = convert_pdf_with_options(bytes, &ConversionOptions::default()).expect("fixture should convert");

    assert_eq!(report.page_count, 1);
    assert!(report.markdown.contains("PaperFlow Fixture"));
    assert!(report.assets.is_empty());
    assert!(report.warnings.iter().all(|warning| warning.page_number.unwrap_or(1) >= 1));
}
