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

Add further self-created or openly licensed fixtures as the extraction pipeline
grows: headings, nested lists, two-column reading order, bordered and whitespace
tables, images/captions, Unicode, rotated text, mixed page sizes, and scanned
pages. Record source and license for every added sample. Never commit private,
sensitive, or unlicensed documents. Prefer semantic assertions over brittle
byte-for-byte output checks.
