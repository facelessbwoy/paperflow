# PDF backend evaluation

**Status:** Evaluation in progress — no backend selected.

PaperFlow's highest-value requirement is structured extraction: text spans, positions, font/style hints, images, and enough geometry to infer reading order and tables. A plain text dump is useful as a baseline but is not sufficient as the final architecture.

## Shortlist

| Candidate | Strengths worth testing | Risks / unknowns |
|---|---|---|
| [pdfplumber (Rust)](https://docs.rs/pdfplumber/latest/pdfplumber/) | Public API exposes characters, words, lines, rectangles, curves, images, bounding boxes, text blocks, table detection, warnings, and a backend trait. Layout-preserving text extraction is documented. | Newer Rust port; maturity, malformed-file behavior, font metadata completeness, performance, and target support need hands-on tests. |
| [pdfium-render](https://docs.rs/pdfium-render/latest/pdfium_render/) | Bindings to Google's PDFium; supports rendering, text and image extraction, page-object inspection, and a broad PDF feature set. | Does not include the native Pdfium library. Runtime packaging/binding is required; Android and desktop packaging need a real prototype. |
| [pdf-extract](https://docs.rs/pdf-extract/latest/pdf_extract/) | Straightforward in-memory text extraction; useful as a low-complexity baseline. | Its documented API is centered on extracted text, so it may not expose enough layout detail for PaperFlow's main fidelity goals. |
| [lopdf](https://docs.rs/lopdf/latest/lopdf/) | Pure Rust PDF object model and document manipulation; can extract text from selected pages. | Lower-level PDF object access means PaperFlow would own more layout reconstruction. Current releases may also have a newer Rust MSRV than this workspace. |

## Initial recommendation

Prototype **pdfplumber first**, with **pdfium-render as the comparison candidate** and **pdf-extract as the text-only baseline**. This is a test order, not a final dependency decision.

Why: pdfplumber's documented API is closest to the geometry-first extraction PaperFlow needs. PDFium is a strong reference implementation for broader PDF behavior, but its native library packaging must be validated against the Android target. The simplest text extractor provides a baseline for implementation effort and text quality.

Do not add any of these crates to `paperflow-core` until the evaluation fixture suite produces comparable results.

## Evaluation corpus

Create small, self-authored PDFs (or use openly licensed samples with their license recorded) that cover:

1. Plain paragraphs with varied font sizes and styles.
2. Headings and nested section hierarchy.
3. Numbered and bulleted lists.
4. Two-column reading order.
5. Tables with borders, whitespace alignment, and merged cells.
6. Embedded images with captions.
7. Unicode and non-Latin text.
8. Headers, footers, page numbers, and multi-page documents.
9. Rotated text and mixed page sizes.
10. A scanned/image-only page (to verify detection and the expected no-OCR behavior).

Keep fixture files small. Do not commit private, sensitive, or unlicensed documents.

## Scorecard

For each candidate, record:

- Build and runtime requirements on Linux and Android targets.
- Text correctness (missing, duplicated, or reordered text).
- Character/word/span coordinates and coordinate-system consistency.
- Font family, size, weight, and style availability.
- Image extraction and image placement metadata.
- Reading-order behavior on multi-column pages.
- Table cell detection and merged-cell behavior.
- Behavior on malformed, encrypted, and image-only PDFs.
- Peak memory, runtime, dependency count, license, and maintenance activity.

Use the same fixtures and assertions for every candidate. Prefer semantic checks over exact byte-for-byte output where whitespace is not meaningful.

## Decision gate

Choose a backend only when:

- It builds for the intended targets or has an acceptable documented integration plan.
- It provides enough source evidence for the document model.
- It passes the common-layout fixtures at an acceptable quality level.
- Its native dependencies, license, and maintenance costs are understood.

If no single candidate meets the requirements, keep the backend adapter boundary and consider a hybrid strategy only after measuring the additional complexity.
