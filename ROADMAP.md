# PaperFlow Roadmap

The roadmap prioritizes a dependable conversion core. Advanced features and UI polish follow real extraction results.

**Current state:** first searchable-PDF conversion is implemented in `paperflow-core`, with a thin HTTP endpoint and a two-engine benchmark. Rich layout recovery and Android validation remain open.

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
- [ ] Group lines into paragraphs.
- [ ] Infer heading levels from typography and layout.
- [ ] Detect ordered and unordered lists.
- [ ] Improve multi-column reading order.
- [ ] Identify recurring headers and footers conservatively.
- [ ] Preserve links and basic inline emphasis.
- [ ] Emit warnings when interpretation is uncertain.

**Exit criteria:** fixtures validate supported common layouts.

## M5 — Tables and images
- [ ] Detect table regions and row/column relationships.
- [ ] Render simple tables as Markdown tables.
- [ ] Define fallbacks for merged or irregular cells.
- [ ] Extract images to a configurable output directory.
- [ ] Link images with stable relative paths.
- [ ] Associate captions only when evidence is strong.
- [ ] Add multi-page table and caption fixtures.

**Exit criteria:** common tables and embedded images survive conversion with documented limitations.

## M6 — API and playground
- [x] Add `POST /api/convert` for raw PDF bytes.
- [x] Enforce a 25 MiB request-body limit.
- [ ] Return structured metadata and warnings.
- [ ] Add API integration tests.
- [ ] Add upload and result views to the frontend.
- [ ] Add copy/download actions and clear error states.

**Exit criteria:** a user can upload a supported PDF in the browser and retrieve Markdown.

## M7 — Advanced documents
- [ ] Evaluate optional OCR for scanned PDFs.
- [ ] Evaluate math extraction and safe fallback representation.
- [ ] Improve footnotes, references, and complex reading order.
- [ ] Add multilingual/Unicode regression coverage.
- [ ] Measure runtime and memory on larger files.

**Exit criteria:** every added capability has fixtures, measurable behavior, and documented limitations.

## M8 — Reuse and release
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

1. Verify the new HTTP conversion route in CI and add API-level tests.
2. Build the structured document model around text spans and geometry.
3. Expand fixtures to cover columns, tables, lists, captions, Unicode, and scanned pages.
4. Validate the pdfplumber Android target before treating it as the long-term backend.
