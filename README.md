# PaperFlow

**A structure-aware PDF-to-Markdown engine written in Rust.**

PaperFlow aims to convert PDFs into useful Markdown while preserving document meaning and organization—not merely extracting a stream of text.

The conversion engine is a reusable Rust library. A small HTTP API and browser playground provide convenient interfaces, while the core remains independent so it can later be embedded in other applications, including an Android learning app.

> **Status:** First searchable-PDF conversion works in `paperflow-core`; the HTTP API exposes `POST /api/convert`. Structured layout recovery is still in progress.

## Goals

- Extract text while retaining page and positional information.
- Recover headings, paragraphs, lists, tables, links, and reading order.
- Preserve useful typography signals such as bold, italic, and heading hierarchy when evidence supports them.
- Extract embedded images and associate captions where reliable.
- Represent mathematical notation without silently damaging it.
- Produce clean, predictable Markdown and warnings for uncertain content.
- Keep the conversion engine reusable outside the web server.

## Architecture

```text
Browser playground (React + TypeScript)
                 |
             HTTP API
            Axum + Tokio
                 |
          paperflow-core
     PDF extraction -> document model
                 |
          Markdown renderer
                 |
           Markdown output

Other applications can embed paperflow-core directly.
```

### Project boundaries

- `crates/paperflow-core` — reusable conversion library, document model, extraction adapter, and Markdown renderer.
- `server` — thin HTTP interface around the core.
- `frontend` — browser playground; no duplicated conversion logic.
- `docs` — architecture, setup, API contract, and technical decisions.
- `tests` — test corpus guidance and, later, regression fixtures.

The core must not depend on Axum or frontend packages. PDF-library-specific types should not leak into the public document model.

## Repository structure

```text
paperflow/
├── Cargo.toml
├── README.md
├── ROADMAP.md
├── .gitignore
├── crates/paperflow-core/
│   ├── Cargo.toml
│   └── src/lib.rs
├── server/
│   ├── Cargo.toml
│   └── src/main.rs
├── frontend/
│   ├── package.json
│   ├── index.html
│   ├── vite.config.ts
│   ├── tsconfig.json
│   └── src/{main.tsx,App.tsx,styles.css}
├── docs/
│   ├── architecture.md
│   ├── getting-started.md
│   └── api.md
└── tests/README.md
```

## Initial technology choices

| Layer | Choice | Reason |
|---|---|---|
| Core | Rust | Reusable, safe library |
| HTTP | Axum + Tokio | Thin async service |
| Frontend | React + TypeScript + Vite | Lightweight playground |
| Serialization | Serde when needed | Explicit data contracts |
| Output | Markdown | Portable and inspectable |

**Current PDF backend:** pdfplumber is integrated as the first structured extraction prototype, with pdf-extract retained as a text-only benchmark baseline. See the [backend evaluation](docs/pdf-backend-evaluation.md) for measured results and remaining Android validation.

## Getting started

Requirements: stable Rust/Cargo, Node.js/npm for the frontend, and Git.

### Rust

From the repository root:

```bash
cargo fmt --all --check
cargo check --workspace
cargo test --workspace
cargo run -p paperflow-server
```

The health route is at `http://127.0.0.1:3000/health`. Convert a searchable PDF with `curl --data-binary @document.pdf -H "Content-Type: application/pdf" http://127.0.0.1:3000/api/convert`.

### Frontend

```bash
cd frontend
npm install
npm run dev
```

The frontend is currently a placeholder; conversion is available through the HTTP endpoint and Rust core API.

## Current limitations

- The first backend is a prototype and Android target compatibility is not yet verified.
- Heading hierarchy, tables, image placement, OCR, and richer layout reconstruction are not implemented yet.
- The HTTP API currently accepts raw PDF bytes and returns Markdown.
- The browser app is a development shell, not a working converter.
- OCR/scanned-PDF support is not part of the first implementation slice.

See [ROADMAP.md](ROADMAP.md) for milestones and acceptance criteria.

## Documentation

- [Architecture](docs/architecture.md)
- [Getting started](docs/getting-started.md)
- [HTTP API](docs/api.md)
- [Roadmap](ROADMAP.md)
- [PDF backend evaluation](docs/pdf-backend-evaluation.md)

## Development principles

1. Build a useful core before polishing the demo.
2. Add dependencies only for demonstrated requirements.
3. Add a regression fixture whenever a conversion bug is fixed.
4. Do not claim feature support without a test.
5. Preserve uncertainty rather than inventing document structure.
6. Avoid queues, microservices, and other infrastructure until measured needs justify them.

## License

No license has been selected. Until one is added, do not assume the code is available for reuse.
