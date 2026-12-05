# M6 — Advanced PDF layout reconstruction and conversion quality

M6 improves the searchable-PDF conversion core without changing the public compatibility APIs or HTTP packaging. The implementation is deliberately heuristic: it preserves evidence from positioned glyphs and emits diagnostics when geometry is not strong enough to support a confident interpretation.

## Implementation

- `layout/regions.rs` partitions reconstructed lines into full-width bands, left-to-right columns, and stacked/sidebar-like regions before paragraph grouping. This prevents text from unrelated regions being merged first.
- `layout/lines.rs` uses vertical-overlap line reconstruction, a separate column-gutter threshold, and a kerning-safe inferred word-gap threshold. `render.rs` groups adjacent spans with the same bold/italic state into one Markdown run rather than emitting per-glyph markers.
- `layout/headings.rs` retains all six heading levels using document-relative font scale, bold/italic ratio, whitespace, family, and structural signals. Ordinary bold paragraph lead-ins followed by lowercase prose are rejected.
- `layout/blocks.rs` and `lib.rs` repair soft/explicit hyphenation and merge only guarded paragraph continuations across a physical page boundary. The merge requires matching horizontal alignment, bottom/top page placement, and continuation-like text.
- Existing M5 table/image/caption components remain separate. Irregular tables use deterministic fallback text and warnings; image assets continue to use bounded, sanitized relative paths.
- `warnings.rs` reports ambiguous reading order, uncertain captions, table fallbacks, and likely scanned/image-only pages through the existing detailed report API.

## Regression corpus

The self-authored PDFs in `tests/fixtures/m6/` cover:

- `06-mixed-layouts.pdf`: full-width band, callout, two body regions, sidebar, style runs, and region ordering;
- `07-hyphenated-boundary.pdf`: a split word at the bottom/top of a real two-page boundary plus an unrelated new paragraph;
- `08-heading-quality.pdf`: distinct typography for H1–H6 and a bold paragraph lead-in that must not become a heading.

The integration tests assert content/order rather than PDF byte output. The fixture PDFs remain excluded from Docker build context by the existing root `.dockerignore` `*.pdf` rule; no Dockerfile or deployment behavior was changed.

## Evidence and benchmark

The benchmark is `cargo bench -p paperflow-core --bench layout_quality`. It runs 50 iterations per fixture on the same machine and compares the pre-M6 raw pdfplumber text extraction path with the full PaperFlow conversion path. Raw extraction is a performance/content baseline, not a claim that it provides equivalent Markdown semantics.

Recorded run:

| Fixture | Raw pdfplumber | PaperFlow conversion | Quality metric |
| --- | ---: | ---: | ---: |
| mixed-layouts | 0.957 ms, 609 chars | 4.354 ms, 652 bytes | 4 |
| hyphenated-boundary | 0.379 ms, 178 chars | 0.769 ms, 185 bytes | 1 |
| heading-quality | 0.374 ms, 190 chars | 0.929 ms, 253 bytes | 6 |

The quality metric is intentionally small and fixture-specific: the mixed fixture counts recovered heading/region/style assertions represented by the benchmark, the hyphenated fixture counts the repaired `international` signal, and the heading fixture counts six heading levels. The authoritative regression evidence is the 20 core unit tests and 9 conversion tests, not this metric alone.

## Known limitations

This milestone does not add OCR, hyperlink annotations, math extraction, multi-page table merging, rotated-text normalization, or a general-purpose visual reading-order solver. PDF producers can encode unusual glyph coordinates, invisible text, or decorative typography in ways that remain ambiguous. Complex merged tables and captions still use the M5 fallback rules. Benchmark timings are hardware- and dependency-sensitive and should be rerun before performance claims.

## Compatibility and deployment

`convert_pdf(bytes)` remains backward-compatible and discards detailed diagnostics as before. `convert_pdf_with_options` remains the detailed Rust API. The HTTP route, request limits, Docker build inputs, frontend packaging, and deployment configuration are unchanged by M6.
