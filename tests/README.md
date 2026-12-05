# Test corpus

The current fixtures are small, self-authored, machine-generated PDFs:

- `fixtures/layout-basic.pdf`: one page with a title-like line and body text.
- `fixtures/multipage.pdf`: two pages to verify page ordering and separators.

Run the core conversion tests with:

```sh
cargo test -p paperflow-core
```

Compare the first structured backend with the text-only baseline using:

```sh
cargo bench -p paperflow-core --bench candidates
```

## M4/M5 coverage

M4 semantic components currently have synthetic unit coverage for list markers, title/subtitle overlap, heading hierarchy, repeated-region helpers, and Markdown rendering behavior. M5 has synthetic coverage for table normalization, cell escaping, caption rules, and safe asset prefixes. The detailed conversion API is covered against the existing searchable fixture.

The committed `fixtures/m45/` corpus adds five self-authored PDFs:

- `01-headings-columns.pdf`: headings, paragraphs, and two-column reading order;
- `02-lists-inline-styles.pdf`: ordered/unordered lists and inline emphasis;
- `03-regular-table.pdf`: a rectangular table and labelled caption;
- `04-images-captions.pdf`: embedded images and strong figure captions;
- `05-irregular-multipage.pdf`: irregular-table fallback, page boundaries, and a multi-page continuation.

The next fixture additions should be self-authored or openly licensed PDFs for:

- ordered/unordered lists and wrapped continuations;
- repeated headers/footers across three or more pages;
- bordered and whitespace tables;
- ragged and merged-cell table fallbacks;
- images with labelled and ambiguous captions;
- multi-page tables and image deduplication;
- Unicode, rotated text, mixed page sizes, and scanned pages.

Record source and license for every added binary sample. Never commit private, sensitive, or unlicensed documents. The user-supplied `drylab.pdf` remains a local regression input and is documented in `docs/drylab-regression.md`, but is not part of the repository fixture corpus.

Prefer semantic assertions over brittle byte-for-byte output checks: content preservation, heading/list roles, table row/column shape, warning codes, page order, relative asset paths, and deterministic repeated runs.
