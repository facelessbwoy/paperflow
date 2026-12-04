FROM node:22-bookworm-slim AS frontend
WORKDIR /app/frontend
COPY frontend/package*.json ./
RUN npm install
COPY frontend/ ./
RUN npm run build

FROM rust:1.89-bookworm AS backend
WORKDIR /app
COPY Cargo.toml ./
COPY crates/paperflow-core/Cargo.toml crates/paperflow-core/Cargo.toml
COPY server/Cargo.toml server/Cargo.toml
COPY crates crates
COPY server server
COPY tests tests
RUN cargo test -p paperflow-core && cargo build --release -p paperflow-server

FROM debian:bookworm-slim
WORKDIR /app
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=backend /app/target/release/paperflow-server ./paperflow-server
COPY --from=frontend /app/frontend/dist ./frontend/dist
ENV RUST_LOG=info
EXPOSE 10000
CMD ["./paperflow-server"]
