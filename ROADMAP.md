# PaperFlow Roadmap

The roadmap prioritizes a dependable conversion core. Advanced features and UI polish follow real extraction results.

**Current state:** searchable-PDF conversion and M6 advanced layout recovery are implemented in `paperflow-core`, with a thin HTTP endpoint and reproducible backend/layout benchmarks. API/playground packaging, OCR, and Android validation remain open.

## M0 — Foundation
- [x] Create Rust workspace and core/server boundaries.
- [x] Add minimal Axum health server.
- [x] Add minimal React/Vite frontend shell.
- [x] Document architecture and implementation sequence.
- [x] Verify clean-checkout Rust and frontend builds in CI.
- [x] Add CI for formatting, Clippy, tests, PDF benchmark, and frontend build.

**Exit criteria:** a fresh checkout passes the documented checks.

## M1 — PDF backend evaluation
- [x] Create a small, self-authored evaluation corpus.
- [x] Document the backend shortlist and evaluation scorecard in [pdf-backend-evaluation.md](docs/pdf-backend-evaluation.md).
- [x] Compare pdfplumber and pdf-extract on text extraction speed and output size.
- [ ] Compare candidate backends on page coordinates and reading order.
- [ ] Check font/style metadata and image extraction.
- [ ] Check license, maintenance, native dependencies, and target-platform support.
- [ ] Prototype Android build implications before committing.
- [ ] Record the production backend decision and limitations in an architecture decision record.

**Exit criteria:** one backend is selected using representative, reproducible quality tests and documented trade-offs.

## M2 — Intermediate document model
- [ ] Define document, page, block, span, and image types.
- [ ] Represent paragraphs, headings, lists, tables, links, and page breaks.
- [ ] Preserve source order, page numbers, and optional bounding boxes.
- [ ] Define conversion options, warnings, and structured errors.
- [ ] Add model and serialization tests.

**Exit criteria:** synthetic documents can be represented and validated independently of a PDF parser.

## M3 — First end-to-end conversion
- [x] Integrate the first backend behind the core conversion API.
- [x] Extract searchable text page-by-page.
- [x] Render extracted text to Markdown with page separators.
- [x] Add single-page, multi-page, and invalid-input fixtures.
- [ ] Extract positional metadata into the PaperFlow model.
- [ ] Add a simple CLI/example for local conversion.
- [ ] Expand fixtures to cover paragraphs and heading hierarchy.

**Exit criteria:** a sample text-based PDF converts to stable, readable Markdown; richer structure follows in M4 and M5.

## M4 — Common structure recovery
- [x] Group lines into paragraphs.
- [x] Infer heading levels from typography and layout.
- [x] Detect ordered and unordered lists conservatively.
- [x] Improve multi-column reading order.
- [x] Identify recurring headers and footers conservatively.
- [ ] Preserve links; basic inline emphasis is supported, but hyperlink annotations still need a backend-neutral model.
- [x] Emit warnings when interpretation is uncertain.

**Exit criteria:** fixtures validate supported common layouts.

## M5 — Tables and images
- [x] Detect table regions and row/column relationships.
- [x] Render simple tables as Markdown tables.
- [x] Define fallbacks for merged or irregular cells.
- [x] Extract images to a configurable output directory.
- [x] Link images with stable relative paths.
- [x] Associate captions only when evidence is strong.
- [ ] Add multi-page table and caption fixtures.

**Exit criteria:** common tables and embedded images survive conversion with documented limitations.

## M6 — Advanced PDF layout reconstruction and conversion quality
- [x] Partition mixed pages into full-width bands, columns, sidebars, and callouts before paragraph grouping.
- [x] Preserve all six Markdown heading levels while rejecting ordinary bold paragraph lead-ins.
- [x] Coalesce inline bold/italic runs, improve glyph spacing, and repair guarded cross-page hyphenation.
- [x] Add mixed-layout, heading-quality, and cross-page regression fixtures and conversion assertions.
- [x] Add ambiguous-order, uncertain-caption, table-fallback, and scanned-page diagnostics.
- [x] Add a reproducible layout-quality benchmark and document evidence and limitations.

**Exit criteria:** representative fixtures validate each claimed behavior and limitations are explicit. See [M6 evidence](docs/m6-layout-quality.md).

## M7 — API and playground
- [x] Add `POST /api/convert` for raw PDF bytes.
- [x] Enforce a 25 MiB request-body limit.
- [ ] Return structured metadata and warnings.
- [ ] Add API integration tests.
- [ ] Add upload and result views to the frontend.
- [ ] Add copy/download actions and clear error states.

**Exit criteria:** a user can upload a supported PDF in the browser and retrieve Markdown.

## M8 — Advanced documents
- [ ] Evaluate optional OCR for scanned PDFs.
- [ ] Evaluate math extraction and safe fallback representation.
- [ ] Improve footnotes, references, and complex reading order.
- [ ] Add multilingual/Unicode regression coverage.
- [ ] Measure runtime and memory on larger files.

**Exit criteria:** every added capability has fixtures, measurable behavior, and documented limitations.

## M9 — Reuse and release
- [ ] Stabilize and document the public Rust API.
- [ ] Document supported targets and native dependencies.
- [ ] Validate the Android integration route.
- [ ] Add malformed-input and resource-limit tests.
- [ ] Select and add a project license.
- [ ] Add versioning and release notes.
- [ ] Publish only when API and dependency choices are stable.

**Exit criteria:** an external Rust consumer can integrate the core independently of the server.

## Working rules

- Keep changes focused on one outcome.
- Add a regression fixture when fixing a conversion bug.
- Do not claim feature support without a test.
- Keep the core independent of HTTP/UI dependencies.
- Prototype risky dependencies before integrating them.
- Reprioritize based on fixture failures and user value.

## Immediate next steps

1. Add a versioned HTTP detailed-report/package route for warnings and extracted assets.
2. Add self-authored/openly licensed M4/M5 fixtures, including irregular and multi-page tables.
3. Carry hyperlink annotations through the backend adapter and render safe Markdown links.
4. Validate the pdfplumber Android target before treating it as the long-term backend.
