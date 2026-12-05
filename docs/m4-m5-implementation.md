# M4/M5 implementation record

## Scope

This change implements the first backend-only M4 and M5 slice while preserving the existing HTTP Markdown response and the legacy `convert_pdf` Rust API. The work is intentionally modular: analysis, rendering, warnings, asset writing, table normalization, captions, and list parsing live in separate files.

The user-supplied `drylab.pdf` remains a local regression input and is not committed.

## Conversion pipeline

The core now follows this flow:

1. `extract.rs` opens the PDF through pdfplumber and normalizes characters into PaperFlow spans.
2. Existing line grouping, XY-cut reading order, paragraph grouping, and typography heading inference run as before.
3. pdfplumber table regions are normalized into PaperFlow table cells.
4. Optional embedded image data is collected with a configurable total byte limit.
5. `captions.rs` associates only strongly labelled nearby captions (`Figure`, `Fig.`, or `Table`) with objects.
6. `warnings.rs` identifies repeated top/bottom regions conservatively and supplies structured warning values.
7. `render.rs` emits paragraphs, headings, ordered/unordered list items, inline bold/italic spans, Markdown tables, image links, captions, and deterministic fallback text.
8. `assets.rs` optionally writes extracted images below a caller-provided output directory using safe relative paths.

## New components

- `layout/lists.rs`: conservative bullet and ordered-marker parsing.
- `layout/tables.rs`: table normalization, overlap detection, and Markdown cell escaping.
- `layout/captions.rs`: strong-evidence caption association.
- `warnings.rs`: warning codes and repeated header/footer detection.
- `render.rs`: Markdown rendering for text, lists, tables, images, captions, and inline styles.
- `assets.rs`: safe deterministic asset paths and bounded filesystem writes.

## New detailed API

The compatibility API remains:

```rust
convert_pdf(bytes) -> Result<Conversion, ConversionError>
```

Detailed callers can use:

```rust
convert_pdf_with_options(bytes, &ConversionOptions) -> Result<ConversionReport, ConversionError>
```

`ConversionOptions` controls image extraction, an optional asset output directory, the relative asset prefix, and the maximum image-byte budget. The default keeps image extraction disabled, so existing callers retain the original Markdown-only behavior.

`ConversionReport` includes Markdown, page count, structured warnings, and asset summaries. Asset bytes remain in the core report while optional filesystem writing is performed only when `asset_output` is explicitly supplied. The core never writes beside an input PDF implicitly.

## M4 behavior

Implemented:

- Existing paragraph grouping and XY-cut multi-column reading order.
- Existing typography-based H1-H6 heading inference, including the corrected structural-label fallback.
- Conservative unordered and ordered list detection.
- Repeated top/bottom region detection across pages; only high-confidence repeated regions are suppressed from rendered Markdown.
- Inline bold and italic rendering from span metadata.
- Structured warning types for uncertain/fallback behavior.

Not claimed:

- Link preservation is not enabled because the current PaperFlow text model does not yet carry backend hyperlink annotations.
- Reading-order confidence scoring is not yet exposed; existing XY-cut behavior remains heuristic.

## M5 behavior

Implemented:

- pdfplumber table discovery mapped to backend-neutral `TableData`.
- Markdown rendering for rectangular, stable-row tables.
- Deterministic tab-separated fallback plus `TableFallback` warning for ragged, missing-cell, or otherwise irregular tables.
- Optional embedded image extraction with deterministic paths such as `images/page-001-image-001.jpg`.
- Safe asset path sanitization and explicit output-directory writes.
- Strong-evidence caption association for labelled nearby captions.
- Captions are rendered once beside their associated table or image.

Limitations:

- Table continuation across page boundaries is not merged automatically.
- Complex merged cells are preserved as fallback text rather than guessed into malformed Markdown.
- The current HTTP route still returns Markdown only; it does not yet package extracted asset files. The detailed Rust API is the integration seam for a future JSON/ZIP API.
- Non-JPEG PDF image streams may be emitted with a conservative extension such as `.bin`; a future asset writer can transcode or validate those formats.
- OCR, scanned-page recovery, math extraction, and advanced link handling remain outside this increment.

## Validation

The core test suite covers:

- list marker parsing;
- table normalization and pipe escaping;
- asset prefix sanitization;
- overlapping display title/subtitle line grouping;
- heading hierarchy regression;
- compatibility conversion behavior;
- detailed report shape and diagnostics.

The real `drylab.pdf` was also run through the detailed API. It converted as three pages with the corrected masthead and no regression in the existing XY-cut reading order. Image-enabled conversion extracted four deterministic assets from that document; the default conversion keeps assets disabled.

The repository now also includes five self-authored regression PDFs under `tests/fixtures/m45/`. They cover headings and columns, lists and inline styles, regular tables, images and captions, and irregular/multi-page content. All five converted successfully; the multi-page fixture produces two pages. These binaries are deterministic test inputs and contain no private or third-party source material.

## Next steps

1. Add wrapped-list, merged-cell, rotated-text, and scanned-page fixtures to extend the current five-file corpus.
2. Add server packaging for Markdown plus assets, likely as a versioned JSON/ZIP response while retaining the current Markdown route.
3. Carry hyperlink annotations through the backend adapter and render safe Markdown links.
4. Add confidence scores and explicit reading-order warnings.
5. Validate the pdfplumber dependency and asset path behavior on the intended Android target before calling M5 production-ready.
