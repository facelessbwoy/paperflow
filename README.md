# PaperFlow

**A structure-aware PDF-to-Markdown engine written in Rust.**

PaperFlow converts searchable PDFs into Markdown using positioned text, typography and page layout signals. The reusable Rust core is exposed through a browser playground and HTTP API.

## Browser playground

The Render deployment is configured through the root `Dockerfile` and `render.yaml`. Once deployed, the service hosts both the React playground and API on the same origin.

## Architecture

- `crates/paperflow-core` — backend-independent document model and PDF extraction/layout pipeline.
- `server` — Axum HTTP API, static frontend hosting and structured diagnostic logs.
- `frontend` — React + TypeScript PDF upload and Markdown inspection playground.
- `docs` — architecture, API and live testing notes.
- `tests` — regression fixtures and candidate benchmarks.

## Local development

Requirements: Rust 1.85+, Node.js 22+, npm.

Build the frontend:

```bash
cd frontend
npm install
npm run build
cd ..
```

Run the API (build the frontend first so Axum can serve `frontend/dist`):

```bash
cargo run -p paperflow-server
```

Open `http://localhost:3000`. The health endpoint is `/health`; PDF conversion is `POST /api/convert` with raw PDF bytes and `Content-Type: application/pdf`.

## Diagnostics and privacy

The server emits structured JSON events for each HTTP request and conversion. Request IDs correlate HTTP lifecycle and conversion events. Logs include timing, response status, upload/output byte counts and page counts. Uploaded PDF bytes and extracted text are not logged or stored by the application.

See [live testing and diagnostics](docs/live-testing.md).

## Current limitations

- The PDF backend is an experimental searchable-PDF prototype.
- Heading and reading-order recovery use geometry/typography heuristics; ambiguous cases are reported rather than silently treated as certain.
- M6 covers mixed regions, six heading levels, inline style runs, guarded cross-page hyphenation, and regression evidence; it does not add OCR, rotated-text normalization, hyperlinks, math extraction, or multi-page table merging.
- Complex merged/irregular tables and ambiguous captions still use deterministic fallbacks and warnings.
- Uploads are limited to 25 MB.
- Render Hobby log retention is limited; this is not a permanent audit store.

See [M6 layout-quality evidence](docs/m6-layout-quality.md) for the fixture corpus, benchmark run, and known limitations.

## Development principles

1. Preserve document structure rather than flattening everything to text.
2. Keep the conversion core independent of the web server.
3. Add a regression fixture when a conversion bug is fixed.
4. Do not claim feature support without evidence.
5. Never log uploaded document contents.

## License

No license has been selected. Until one is added, do not assume the code is available for reuse.
