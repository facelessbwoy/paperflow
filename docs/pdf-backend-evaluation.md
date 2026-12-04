# PDF backend evaluation

**Status:** First backend integrated; comparative benchmark runs in CI.

## Current implementation

PaperFlow's first working backend is **pdfplumber 0.4.1**, isolated behind
`paperflow_core::convert_pdf`. It extracts text page-by-page and preserves page
boundaries in the Markdown output. This is an initial searchable-PDF baseline,
not the finished fidelity layer: heading hierarchy, tables, image placement,
OCR, and advanced reading-order reconstruction are not yet emitted as Markdown.

The Rust pdfplumber crate is explicitly alpha and documents coordinate-aware
text, words, shapes, images, and table extraction. Its API accepts in-memory
bytes, which keeps the core independent of filesystem and HTTP concerns.
See the [crate API](https://docs.rs/pdfplumber/latest/pdfplumber/) and
[release maturity notes](https://docs.rs/crate/pdfplumber/latest).

The workspace MSRV is now Rust 1.85 because this pdfplumber release uses the
Rust 2024 edition. Android target compatibility remains unverified and is a
separate gate before PaperFlow adopts it in the learning app.

## Candidates

| Candidate | Evaluation status | Notes |
|---|---|---|
| [pdfplumber](https://docs.rs/pdfplumber/latest/pdfplumber/) | Integrated; benchmarked in CI | Structured extraction API with text, coordinates, shapes, images, and tables; alpha maturity. |
| [pdf-extract](https://docs.rs/pdf-extract/0.7.12/pdf_extract/) | Benchmark-only baseline | Text extraction comparison; no structured layout model exposed by the API used here. |
| [pdfium-render](https://docs.rs/pdfium-render/latest/pdfium_render/) | Deferred | Broad PDF capabilities, but requires a separately supplied native PDFium library at runtime. Add once the Android and desktop packaging strategy can be tested. |

## Reproducible fixtures

The checked-in fixtures are self-authored, small, machine-generated PDFs:

- `tests/fixtures/layout-basic.pdf`: title-like text and body lines.
- `tests/fixtures/multipage.pdf`: two pages with separate section labels.

They are intentionally minimal and ASCII-only at this stage. They test parser
plumbing and page-boundary behavior, not the full layout requirements. Extend
the corpus with lists, columns, tables, captions, Unicode, rotation, and
image-only pages before making a production backend decision.

## Benchmark

Run the same in-memory fixtures through pdfplumber and pdf-extract:

```sh
cargo bench -p paperflow-core --bench candidates
```

Each fixture is opened and extracted 50 times per candidate. The benchmark
prints average milliseconds per iteration and extracted character counts.
Run both candidates on the same machine and toolchain; timings from different
CI workers are not directly comparable. GitHub Actions runs this benchmark
after the Rust tests and retains the measurements in the job log.

Observed CI baseline (Ubuntu, Rust 1.100.1, 50 iterations per fixture):

| Fixture | pdfplumber | pdf-extract |
|---|---:|---:|
| Basic, one page | 0.186 ms/iteration | 0.778 ms/iteration |
| Multi-page | 0.190 ms/iteration | 1.500 ms/iteration |

These tiny synthetic PDFs are useful for a plumbing and speed baseline only.
The character counts differed between engines, so speed alone is not a fidelity
score. Timings are machine-specific and should only be compared on the same
runner/toolchain.

This benchmark currently excludes pdfium-render because its native runtime
library is not provisioned in CI. It is therefore a two-candidate extraction
baseline, not a complete three-way benchmark.

## Next decision gates

1. Confirm CI compilation, tests, and benchmark results on the new dependency set.
2. Verify pdfplumber builds for the Android Rust target used by the app.
3. Expand fixtures to cover real structure (especially columns, tables, lists,
   captions, and Unicode) and assert semantic extraction quality.
4. Expand geometry/typography assertions and add multi-column, table, caption,
   and Unicode fixtures; validate the reading-order heuristic against them.
