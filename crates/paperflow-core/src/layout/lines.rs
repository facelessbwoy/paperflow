use crate::model::{BoundingBox, TextLine, TextSpan};

/// Group glyphs into visual rows using vertical overlap, then split each row
/// at a real column gutter. Overlap is measured against the smaller glyph so
/// superscripts and subscripts can remain attached to their baseline line.
pub(crate) fn group_spans_into_lines(spans: &[TextSpan], page_width: f64) -> Vec<TextLine> {
    let mut sorted = spans.to_vec();
    sorted.sort_by(|a, b| {
        a.bbox
            .center_y()
            .total_cmp(&b.bbox.center_y())
            .then_with(|| a.bbox.x0.total_cmp(&b.bbox.x0))
    });

    let mut rows: Vec<Vec<TextSpan>> = Vec::new();
    for span in sorted {
        let row_index = rows
            .iter()
            .enumerate()
            .filter_map(|(index, row)| {
                let overlap = row
                    .iter()
                    .map(|item| vertical_overlap_ratio(item.bbox, span.bbox))
                    .fold(0.0_f64, f64::max);
                let center_delta = (row.iter().map(|item| item.bbox.center_y()).sum::<f64>()
                    / row.len() as f64
                    - span.bbox.center_y())
                .abs();
                // A large display glyph can overlap a nearby subtitle or label
                // in its bounding box. Using the largest font size here makes
                // those different visual rows collapse into one line. The
                // smaller participating size gives a tighter baseline window,
                // while still allowing superscripts/subscripts to stay with
                // their main line.
                let baseline_limit = row
                    .iter()
                    .map(|item| item.font_size)
                    .fold(span.font_size, f64::min)
                    * 0.55;
                (overlap >= 0.50 && center_delta <= baseline_limit).then_some((index, overlap))
            })
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(index, _)| index);

        if let Some(index) = row_index {
            rows[index].push(span);
        } else {
            rows.push(vec![span]);
        }
    }

    let mut lines = Vec::new();
    for mut row in rows {
        row.sort_by(|a, b| a.bbox.x0.total_cmp(&b.bbox.x0));
        let mut segment: Vec<TextSpan> = Vec::new();

        for span in row {
            if let Some(previous) = segment.last() {
                let gap = span.bbox.x0 - previous.bbox.x1;
                let font_size = previous.font_size.max(span.font_size).max(1.0);
                // Keep a narrow inter-column gutter separate without splitting
                // ordinary word spacing into independent lines.
                let gutter = (font_size * 0.85).max(page_width * 0.008);
                if gap > gutter {
                    if let Some(line) = make_line(std::mem::take(&mut segment)) {
                        lines.push(line);
                    }
                }
            }
            segment.push(span);
        }
        if let Some(line) = make_line(segment) {
            lines.push(line);
        }
    }

    lines.sort_by(|a, b| {
        a.bbox
            .y0
            .total_cmp(&b.bbox.y0)
            .then_with(|| a.bbox.x0.total_cmp(&b.bbox.x0))
    });
    lines
}

fn vertical_overlap_ratio(a: BoundingBox, b: BoundingBox) -> f64 {
    let overlap = (a.y1.min(b.y1) - a.y0.max(b.y0)).max(0.0);
    let smaller_height = (a.y1 - a.y0).min(b.y1 - b.y0);
    if smaller_height <= 0.0 {
        0.0
    } else {
        overlap / smaller_height
    }
}

fn make_line(spans: Vec<TextSpan>) -> Option<TextLine> {
    let first = spans.first()?;
    let bbox = spans
        .iter()
        .skip(1)
        .fold(first.bbox, |acc, span| acc.union(span.bbox));
    let mut text = String::new();
    let mut previous_right: Option<f64> = None;
    let mut previous_size = first.font_size;

    for span in &spans {
        let explicit_space = span.text.chars().all(char::is_whitespace);
        if explicit_space {
            if !text.ends_with(' ') && !text.is_empty() {
                text.push(' ');
            }
            previous_right = Some(span.bbox.x1);
            previous_size = span.font_size;
            continue;
        }

        if let Some(right) = previous_right {
            let gap = span.bbox.x0 - right;
            // Infer a boundary only when the PDF did not provide a space glyph.
            // PDF character boxes often leave small kerning gaps; requiring a
            // larger relative gap avoids turning those gaps into intra-word spaces.
            let word_gap = (previous_size.max(span.font_size).max(1.0) * 0.20).max(0.8);
            if gap > word_gap && !text.ends_with(' ') {
                text.push(' ');
            }
        }
        text.push_str(&span.text);
        previous_right = Some(span.bbox.x1);
        previous_size = span.font_size;
    }

    Some(TextLine {
        text: text.trim().to_owned(),
        bbox,
        spans,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn span_at(text: &str, x0: f64, x1: f64, y0: f64, y1: f64, size: f64) -> TextSpan {
        TextSpan {
            text: text.into(),
            bbox: BoundingBox { x0, y0, x1, y1 },
            font_name: "Test-Regular".into(),
            font_size: size,
            bold: false,
            italic: false,
        }
    }

    fn span(text: &str, x0: f64, x1: f64) -> TextSpan {
        span_at(text, x0, x1, 0.0, 10.0, 10.0)
    }

    #[test]
    fn preserves_explicit_space_characters() {
        let spans = vec![
            span("Hello", 0.0, 25.0),
            span(" ", 25.0, 29.0),
            span("world", 29.0, 54.0),
        ];
        let lines = group_spans_into_lines(&spans, 600.0);
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].text, "Hello world");
    }

    #[test]
    fn splits_a_narrow_two_column_gutter() {
        let spans = vec![span("left", 0.0, 20.0), span("right", 32.0, 58.0)];
        let lines = group_spans_into_lines(&spans, 600.0);
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].text, "left");
        assert_eq!(lines[1].text, "right");
    }

    #[test]
    fn joins_spans_with_baseline_shift_when_vertical_overlap_is_sufficient() {
        let spans = vec![
            span_at("H", 0.0, 7.0, 2.0, 12.0, 10.0),
            span_at("2", 7.5, 12.0, 0.0, 7.0, 7.0),
            span_at("O", 12.5, 20.0, 1.5, 11.5, 10.0),
        ];
        let lines = group_spans_into_lines(&spans, 600.0);
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].text, "H2O");
    }

    #[test]
    fn keeps_separate_rows_when_vertical_overlap_is_below_half() {
        let spans = vec![
            span_at("first", 0.0, 20.0, 0.0, 10.0, 10.0),
            span_at("second", 0.0, 25.0, 6.0, 16.0, 10.0),
        ];
        let lines = group_spans_into_lines(&spans, 600.0);
        assert_eq!(lines.len(), 2);
    }

    #[test]
    fn keeps_overlapping_display_title_and_subtitle_on_separate_lines() {
        let spans = vec![
            span_at("Title", 0.0, 100.0, 0.0, 80.0, 80.0),
            span_at("subtitle", 100.0, 150.0, 70.0, 83.0, 13.0),
        ];
        let lines = group_spans_into_lines(&spans, 600.0);
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].text, "Title");
        assert_eq!(lines[1].text, "subtitle");
    }
}
