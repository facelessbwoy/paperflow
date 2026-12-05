# HTTP API

The HTTP service is a thin adapter around `paperflow-core`.

## `GET /health`

Returns a plain-text status response for local development.

## `POST /api/convert`

Accepts raw PDF bytes in the request body and returns a structured conversion payload containing Markdown and any extracted image assets.

Request headers:

- `Content-Type: application/pdf`

Response:

- `200 OK` with a JSON response containing `markdown`, `page_count`, and `assets`.
- Each asset includes `file_name`, `mime_type`, `page_number`, `byte_count`, and `data_base64` (standard Base64-encoded image bytes).
- The browser playground displays an Assets tab. When assets are present, its download action packages the Markdown file and all extracted assets into a ZIP; without assets it downloads Markdown directly.
- `x-paperflow-page-count` reports the number of pages read.
- `x-paperflow-warning` may be present when the server detects very low extracted content.
- `422 Unprocessable Entity` when the input cannot be parsed as a PDF.

The request body is limited to 25 MiB. The endpoint processes the document synchronously, enables bounded embedded-image extraction, and returns the image bytes in the JSON payload. It does not write uploaded PDFs or extracted files to a temporary directory.

Example:

```sh
curl --data-binary @document.pdf \
  -H "Content-Type: application/pdf" \
  http://127.0.0.1:3000/api/convert
```

## Detailed Rust API

The compatibility function remains:

```rust
paperflow_core::convert_pdf(bytes)
```

Callers that need diagnostics, table/image metadata, or optional image extraction can use:

```rust
paperflow_core::convert_pdf_with_options(bytes, &paperflow_core::ConversionOptions::default())
```

`ConversionOptions` supports image extraction, an explicit asset output directory, a relative asset prefix, and an image-byte budget. The default does not extract images. When an output directory is supplied, images are written below that directory using deterministic relative paths; no input-adjacent or absolute path is emitted into Markdown.

The HTTP route uses `convert_pdf_with_options` with image extraction enabled and returns Markdown plus extracted asset data. The browser creates a ZIP locally so the API does not need to persist generated archives.

## Current conversion scope

M4 supports paragraph grouping, typography-based headings, conservative ordered/unordered lists, repeated header/footer suppression when repeated regions are unambiguous, and span-local bold/italic rendering. M6 extends this with mixed-layout region ordering, all six heading levels, coalesced inline style runs, guarded cross-page hyphenation repair, and diagnostics for ambiguous reading order. Link annotations are not yet carried through the PaperFlow model.

M5 supports simple rectangular tables, deterministic tab-separated fallbacks for irregular tables, optional embedded image extraction, safe relative asset paths, and strong-evidence `Figure`/`Fig.`/`Table` captions. M6 keeps those fallbacks and adds uncertain-caption and scanned-page diagnostics. Multi-page table merging, OCR, complex merged cells, rotated-text normalization, and advanced image transcoding are not yet supported.

The core library remains independently usable without the HTTP server.
