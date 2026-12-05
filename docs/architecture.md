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
- `paperflow-server` adapts HTTP requests to the core.
- `frontend` calls the HTTP API and contains no PDF interpretation logic.

The core must not depend on Axum or React. The server currently uses the compatibility Markdown conversion path; a future versioned API can package the detailed report and extracted assets.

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

## Backend decision

pdfplumber remains the experimental backend. Its table and image APIs are now used behind the PaperFlow conversion boundary, but Android portability, complex table fidelity, and image transcoding still require validation. Record any production backend decision in an architecture decision record before claiming long-term backend stability.
