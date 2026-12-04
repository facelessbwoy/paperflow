# API design (planned)

The HTTP service is a thin adapter around `paperflow-core`.

## Current endpoint

### `GET /health`

Returns a plain-text status response for local development.

## Planned endpoint

### `POST /api/v1/convert`

Accepts a PDF upload as multipart form data.

Provisional response:

```json
{
  "markdown": "# Converted document",
  "warnings": [],
  "metadata": { "page_count": 1 }
}
```

The exact schema will be finalized with the document model.

## Requirements

- Configurable upload-size limit.
- Input validation and actionable errors.
- Safe temporary-file handling and cleanup.
- No server filesystem paths in client-facing errors.
- Warnings for ambiguous or unsupported content.
- Keep conversion synchronous initially; add background processing only if measured workloads require it.

The conversion endpoint is not implemented yet.
