# PaperFlow Roadmap

The roadmap prioritizes a dependable conversion core. Advanced features and UI polish follow real extraction results.

**Current state:** initial scaffold; no PDF parser or conversion pipeline is implemented.

## M0 — Foundation
- [x] Create Rust workspace and core/server boundaries.
- [x] Add minimal Axum health server.
- [x] Add minimal React/Vite frontend shell.
- [x] Document architecture and implementation sequence.
- [ ] Verify clean-clone Rust and frontend builds.
- [ ] Add CI for formatting, checks, tests, and frontend build.

**Exit criteria:** a fresh checkout passes the documented checks.

## M1 — PDF backend evaluation
- [ ] Build a small, legally usable evaluation corpus.\n- [x] Document the initial backend shortlist and evaluation scorecard in [pdf-backend-evaluation.md](docs/pdf-backend-evaluation.md).
- [ ] Compare candidate backends on text extraction and page coordinates.
- [ ] Check font/style metadata and image extraction.
- [ ] Check license, maintenance, native dependencies, and target-platform support.
- [ ] Prototype Android build implications before committing.
- [ ] Record the decision and limitations in an architecture decision record.

**Exit criteria:** one backend is selected using reproducible tests and documented trade-offs.

## M2 — Intermediate document model
- [ ] Define document, page, block, span, and image types.
- [ ] Represent paragraphs, headings, lists, tables, links, and page breaks.
- [ ] Preserve source order, page numbers, and optional bounding boxes.
- [ ] Define conversion options, warnings, and structured errors.
- [ ] Add model and serialization tests.

**Exit criteria:** synthetic documents can be represented and validated without a PDF parser.

## M3 — First end-to-end conversion
- [ ] Integrate the selected backend behind an adapter.
- [ ] Extract text and positional metadata.
- [ ] Normalize extraction into the PaperFlow model.
- [ ] Implement deterministic Markdown rendering.
- [ ] Add a simple CLI/example for local conversion.
- [ ] Add paragraph and heading fixtures.

**Exit criteria:** a sample text-based PDF converts to stable, readable Markdown.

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
- [ ] Add `POST /api/v1/convert` for PDF upload.
- [ ] Enforce upload limits and safe temporary-file handling.
- [ ] Return Markdown, metadata, and warnings.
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

1. Verify clean-build checks and add CI.
2. Assemble representative PDF fixtures.
3. Compare extraction backends.
4. Choose a backend and document the trade-offs.
