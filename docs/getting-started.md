# Getting started

## Requirements

- Rust 1.85 or newer and Cargo
- Node.js and npm for the frontend
- Git

## Rust workspace

From the repository root:

```bash
cargo fmt --all --check
cargo check --workspace
cargo test --workspace
cargo run -p paperflow-server
```

The API health route is at `http://127.0.0.1:3000/health`.

Convert a searchable PDF:

```bash
curl --data-binary @document.pdf \
  -H "Content-Type: application/pdf" \
  http://127.0.0.1:3000/api/convert
```

The response body is Markdown. The `x-paperflow-page-count` response header
contains the page count. Requests are limited to 25 MiB.

The core library can also be embedded directly:

```rust
let pdf_bytes = std::fs::read("document.pdf")?;
let result = paperflow_core::convert_pdf(&pdf_bytes)?;
println!("{}", result.markdown);
```

## Frontend

```bash
cd frontend
npm install
npm run dev
```

The frontend remains a placeholder; the conversion API is available independently.
