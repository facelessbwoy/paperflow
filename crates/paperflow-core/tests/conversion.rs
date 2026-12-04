use paperflow_core::convert_pdf;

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
