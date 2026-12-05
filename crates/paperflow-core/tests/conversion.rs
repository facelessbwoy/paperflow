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

    assert!(result
        .markdown
        .lines()
        .any(|line| line.starts_with("# ") || line.starts_with("## ") || line.starts_with("### ")));
}

#[test]
fn detailed_report_preserves_markdown_and_exposes_diagnostics() {
    let bytes = include_bytes!("../../../tests/fixtures/layout-basic.pdf");
    let report = convert_pdf_with_options(bytes, &ConversionOptions::default())
        .expect("fixture should convert");

    assert_eq!(report.page_count, 1);
    assert!(report.markdown.contains("PaperFlow Fixture"));
    assert!(report.assets.is_empty());
    assert!(report
        .warnings
        .iter()
        .all(|warning| warning.page_number.unwrap_or(1) >= 1));
}

#[test]
fn m6_mixed_layout_keeps_regions_ordered_and_style_runs_compact() {
    let bytes = include_bytes!("../../../tests/fixtures/m6/06-mixed-layouts.pdf");
    let result = convert_pdf(bytes).expect("mixed-layout fixture should convert");

    let full_width = result
        .markdown
        .find("Full-width section")
        .expect("full-width band should be present");
    let left = result
        .markdown
        .find("Left Region")
        .expect("left region should be present");
    let right = result
        .markdown
        .find("Right Region")
        .expect("right region should be present");
    assert!(full_width < left && left < right);
    assert!(!result.markdown.contains("**M****i****x"));
    assert!(result.markdown.contains("**Mixed Layout Reconstruction**"));
    assert!(!result.markdown.contains("separa te"));
    assert!(!result.markdown.contains("It s"));
    assert!(!result.markdown.contains("shoul d"));
}

#[test]
fn m6_heading_fixture_preserves_all_six_levels_without_promoting_lead_in() {
    let bytes = include_bytes!("../../../tests/fixtures/m6/08-heading-quality.pdf");
    let result = convert_pdf(bytes).expect("heading-quality fixture should convert");

    for marker in ["# ", "## ", "### ", "#### ", "##### ", "###### "] {
        assert!(
            result.markdown.lines().any(|line| line.starts_with(marker)),
            "missing {marker:?}"
        );
    }
    assert!(!result
        .markdown
        .lines()
        .any(|line| line.starts_with("# Important:")));
}

#[test]
fn m6_cross_page_hyphenation_repairs_only_the_matching_continuation() {
    let bytes = include_bytes!("../../../tests/fixtures/m6/07-hyphenated-boundary.pdf");
    let result = convert_pdf(bytes).expect("hyphenated-boundary fixture should convert");

    assert_eq!(result.page_count, 2);
    assert!(result.markdown.contains("international reconstruction"));
    assert!(!result.markdown.contains("inter-"));
    assert!(result.markdown.contains("A new paragraph remains separate"));
}
