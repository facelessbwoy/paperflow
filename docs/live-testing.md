# Production-like browser testing

PaperFlow is deployed as one Render Docker web service. Axum serves the Vite frontend and the conversion API from the same origin.

## Test the live engine

1. Open the PaperFlow URL.
2. Wait for the Engine online indicator.
3. Upload a searchable PDF (up to 25 MB).
4. Convert and inspect the Markdown output.
5. When reporting a problem, include the Trace ID shown below the output or in the error message.

Use documents you are allowed to share and that do not contain private or sensitive information.

## Diagnostic events

The server writes structured JSON logs to stdout/stderr. Render collects these application logs. Each request has a request ID, method, path, status, content length and elapsed time. Conversion events additionally record upload byte count, output byte count, page count, duration and failure reason.

The uploaded PDF and extracted text are never written to application logs or saved to disk by the API. The request ID is returned in the `x-request-id` response header and can be used to correlate request and conversion events.

Render Hobby workspaces retain logs for 7 days. Logs are not permanent storage. Export/stream them to an external logging destination if longer retention becomes necessary.

## Operational limits

- Maximum PDF upload: 25 MB.
- The current service uses Render's free web-service plan, which can spin down after inactivity.
- Scanned/image-only PDFs are not supported by OCR yet.
- The parser and layout reconstruction remain experimental; malformed PDFs may fail.
