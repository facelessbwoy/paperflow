# HTTP API

The HTTP service is a thin adapter around `paperflow-core`.

## `GET /health`

Returns a plain-text status response for local development.

## `POST /api/convert`

Accepts the raw PDF bytes in the request body.

Request headers:

- `Content-Type: application/pdf`

Response:

- `200 OK` with Markdown in the response body.
- `Content-Type: text/markdown; charset=utf-8`.
- `x-paperflow-page-count` reports the number of pages read.
- `422 Unprocessable Entity` when the input cannot be parsed as a PDF.

The request body is limited to 25 MiB. The endpoint processes the document
synchronously and does not write it to a temporary file.

Example:

```sh
curl --data-binary @document.pdf \
  -H "Content-Type: application/pdf" \
  http://127.0.0.1:3000/api/convert
```

## Current conversion scope

The first backend extracts searchable page text and inserts Markdown
horizontal rules between non-empty pages. It does not yet infer heading
levels, tables, image placement, or OCR text. Those features require the
structured document model and expanded fixture suite.

The core library remains independently usable without the HTTP server.
