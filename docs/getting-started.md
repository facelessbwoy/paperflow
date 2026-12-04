# Getting started

## Requirements

- Stable Rust toolchain and Cargo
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

## Frontend

```bash
cd frontend
npm install
npm run dev
```

The frontend is currently a placeholder. PDF upload and conversion are not implemented.
