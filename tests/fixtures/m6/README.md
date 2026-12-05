# M6 layout-quality fixtures

These self-authored PDFs target the M6 reconstruction changes:

- `06-mixed-layouts.pdf`: full-width band, two-column body, narrow sidebar, callout, and inline style runs.
- `07-hyphenated-boundary.pdf`: `inter-` at the bottom of page one and `national` at the top of page two, followed by an unrelated paragraph.
- `08-heading-quality.pdf`: six typography levels plus a bold paragraph lead-in that should not be promoted.

The conversion assertions live in `crates/paperflow-core/tests/conversion.rs`; the PDFs are excluded from Docker build context by the repository-wide `*.pdf` rule in `.dockerignore`.
