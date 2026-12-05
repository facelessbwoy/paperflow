# Architecture

## Conversion pipeline

1. Validate input: file size, type, options, and basic PDF readability.
2. Extract text, page geometry, font/style hints, table regions, and optional image data through the replaceable pdfplumber backend.
3. Normalize backend output into PaperFlow's own spans, lines, blocks, table cells, and image asset records.
4. Analyze paragraphs, headings, lists, captions, repeated headers/footers, and table validity.
5. Render deterministic Markdown with warnings, captions, tables, and relative image links.
6. Optionally write image assets below an explicitly supplied output directory.

## Dependency direction

- `paperflow-core` owns the public model and conversion pipeline.
- `paperflow-core/src/extract.rs` is the backend adapter/orchestration boundary.
- `paperflow-core/src/layout/` owns backend-neutral geometry and semantic recovery.
- `paperflow-core/src/render.rs` owns Markdown formatting only.
- `paperflow-core/src/assets.rs` owns deterministic, safe asset writes.
- `paperflow-server` adapts HTTP requests to the core and serializes extracted image bytes for browser clients.
- `frontend` calls the HTTP API, previews assets, and packages Markdown plus images into a ZIP without interpreting PDF structure.

The core must not depend on Axum or React. The server uses the detailed conversion API with image extraction enabled; the browser packages the returned asset bytes alongside Markdown for download.

## Intermediate model

Preserve semantic content and useful provenance: page number, optional bounding boxes, source order, and style hints. Missing metadata must be representable. Tables and images are represented in the detailed conversion report without forcing them into the legacy text-only `DocumentPage` shape. Uncertain tables use deterministic fallback text and warnings instead of silently dropping content.

## M4 components

- `layout/lists.rs` detects conservative ordered/unordered markers.
- `warnings.rs` detects repeated top/bottom regions across pages.
- `render.rs` renders paragraphs, headings, lists, and span-local emphasis.
- Existing `columns.rs`, `lines.rs`, `blocks.rs`, and `headings.rs` remain focused on geometry and typography.

## M5 components

- `layout/tables.rs` validates and normalizes detected table rows/cells.
- `layout/captions.rs` associates only strongly labelled nearby captions.
- `assets.rs` writes bounded image bytes to safe relative paths.
- `extract.rs` maps pdfplumber table/image data into PaperFlow-neutral records.
- `render.rs` emits Markdown tables, image links, and captions.

## M6 layout-quality components

- `layout/regions.rs` partitions reconstructed lines into full-width, column, and stacked/sidebar regions before paragraph grouping.
- `layout/lines.rs` separates visual rows, true column gutters, and ordinary glyph/word spacing; `layout/blocks.rs` then joins paragraphs with Unicode-aware hyphenation repair.
- `layout/headings.rs` maps document-relative typography to H1–H6 while rejecting ordinary bold lead-ins; `render.rs` coalesces adjacent style-equivalent spans into inline Markdown runs.
- `lib.rs` applies guarded cross-page continuation merging only when bottom/top placement, alignment, and continuation text all support it.
- `warnings.rs` owns ambiguous reading-order, uncertain-caption, table-fallback, and scanned-page diagnostics.

The M6 implementation and evidence are documented in [m6-layout-quality.md](m6-layout-quality.md). It does not change the server/frontend dependency direction or deployment packaging.

## Backend decision

pdfplumber remains the experimental backend. Its table and image APIs are now used behind the PaperFlow conversion boundary, but Android portability, complex table fidelity, and image transcoding still require validation. Record any production backend decision in an architecture decision record before claiming long-term backend stability.
