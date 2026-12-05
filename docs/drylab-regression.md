# drylab.pdf regression report

## Scope

This report records the backend-only investigation of the user-supplied `drylab.pdf` newsletter. The PDF was used locally for reproduction and is intentionally not committed to the repository because it is a user-provided document. No frontend changes were made.

## Reproduction

The input is a searchable, three-page A4 PDF produced by Prince 16. It contains a large masthead, a smaller subtitle drawn close to the masthead, two-column newsletter content, and a decorative meetings/locations band.

The baseline backend response was HTTP 200 with three pages, but the Markdown contained visible extraction defects:

- `DrylabfNor investoers & friewnds · May 2s017` instead of separate masthead and subtitle lines.
- `meetings NY · SF LA · LV` was merged with nearby decorative and partner-list glyphs and promoted to an unexpected heading level.
- The output looked superficially successful because the API returned 200, but visual structure was damaged.

A direct comparison showed that `pdfplumber` itself extracted the title and subtitle correctly. The corruption occurred later in PaperFlow's geometry-aware line grouping.

## Root causes

### 1. Large display glyphs absorbed nearby subtitle glyphs

The title uses 80-point glyphs whose bounding boxes extend down to the same vertical area occupied by the 13-point subtitle. The line grouper decided whether a glyph belonged to an existing row using the largest font size in that row:

```text
baseline_limit = largest_font_size * 0.55
```

That made the allowable baseline window roughly 44 points for the masthead. Subtitle glyphs were therefore assigned to the title row, and the x-sort interleaved them into words such as `DrylabfNor`.

The same oversized-glyph behavior affected the decorative `meetings` band.

### 2. Heading-level mapping regressed a tested structural case

The recent H1-H6 mapping added an H6 fall-through for body-sized bold/structural labels. The existing regression test for `New capital:` then failed because it changed from the intended H2 to H6. This was an independent heading heuristic regression exposed while validating the PDF fix.

## Fixes applied

### Line grouping

`crates/paperflow-core/src/layout/lines.rs` now uses the smallest participating font size for the baseline window. This creates a tight comparison for a large title plus small adjacent subtitle while still allowing superscripts and subscripts to remain attached to their baseline line.

A regression test now covers a large display title whose bounding box overlaps a smaller subtitle.

### Heading inference

`crates/paperflow-core/src/layout/headings.rs` now preserves clearly structural body-sized labels as H2 before the generic H6 fallback. The existing heading regression remains green.

## Verification

The repaired backend was rebuilt and the actual `drylab.pdf` was posted to `POST /api/convert`.

- HTTP status: 200
- Reported page count: 3
- Output: `DrylabNews` on its own line, followed by `for investors & friends · May 2017` on its own line
- No masthead glyph interleaving was observed
- Existing backend tests: 14 passed, 0 failed
- New overlap regression: passed
- The supplied PDF was not committed

## Way forward

1. Add a small set of openly licensed or self-authored fixtures that exercise overlapping display text, subtitles, decorative bands, and mixed-size typography.
2. Add semantic output assertions for heading levels and line separation, not just “contains text” checks.
3. Revisit decorative-band handling separately from heading inference so visual labels are not treated as ordinary document headings without sufficient structural evidence.
4. Add a backend regression command or fixture harness that can run a local PDF through the API and record page count, output length, and key semantic checks.
5. Keep OCR, table reconstruction, and image placement out of this fix; they remain separate documented limitations.
