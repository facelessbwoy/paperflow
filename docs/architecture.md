# Architecture

## Conversion pipeline

1. Validate input: file size, type, options, and basic PDF readability.
2. Extract text, page geometry, font/style hints, and images through a replaceable backend.
3. Normalize backend output into PaperFlow's own document model.
4. Analyze paragraphs, headings, lists, tables, captions, and reading order.
5. Render deterministic Markdown with warnings and metadata.

## Dependency direction

- `paperflow-core` owns the public model and conversion pipeline.
- `paperflow-server` adapts HTTP requests to the core.
- `frontend` calls the HTTP API and contains no PDF interpretation logic.

The core must not depend on Axum or React. Keep backend-specific types behind an adapter.

## Intermediate model

Preserve semantic content and useful provenance: page number, optional bounding boxes, source order, and style hints. Missing metadata must be representable. Avoid forcing uncertain classifications into confident-looking structures.

## Backend decision

No PDF backend is selected yet. Evaluate candidates with the same fixtures. Compare extraction fidelity, coordinates, font metadata, image support, license, maintenance, native build requirements, and Android portability. Record the result in an architecture decision record before adding the chosen dependency.
