use crate::model::{BoundingBox, TextLine, TextSpan};

/// Group glyphs into visual rows, then split each row at a column gutter.
/// The gutter threshold is deliberately much larger than normal word spacing.
pub(crate) fn group_spans_into_lines(spans: &[TextSpan], page_width: f64) -> Vec<TextLine> {
    let mut sorted = spans.to_vec();
    sorted.sort_by(|a, b| {
        a.bbox.center_y().total_cmp(&b.bbox.center_y())
            .then_with(|| a.bbox.x0.total_cmp(&b.bbox.x0))
    });

    let mut rows: Vec<Vec<TextSpan>> = Vec::new();
    for span in sorted {
        let tolerance = (span.font_size * 0.45).max(2.0);
        let row_index = rows.iter().position(|row| {
            let center = row.iter().map(|item| item.bbox.center_y()).sum::<f64>() / row.len() as f64;
            (center - span.bbox.center_y()).abs() <= tolerance
        });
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
                let gutter = (font_size * 1.8).max(page_width * 0.02);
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

    lines.sort_by(|a, b| a.bbox.y0.total_cmp(&b.bbox.y0)
        .then_with(|| a.bbox.x0.total_cmp(&b.bbox.x0)));
    lines
}

fn make_line(spans: Vec<TextSpan>) -> Option<TextLine> {
    let first = spans.first()?;
    let bbox = spans.iter().skip(1).fold(first.bbox, |acc, span| acc.union(span.bbox));
    let mut text = String::new();
    let mut previous_right: Option<f64> = None;
    let mut previous_size = first.font_size;

    for span in &spans {
        if let Some(right) = previous_right {
            let gap = span.bbox.x0 - right;
            // Positive glyph-to-glyph kerning gaps are common. Only a gap
            // proportional to the font size is treated as a word boundary.
            let word_gap = (previous_size.max(span.font_size).max(1.0) * 0.24).max(0.8);
            if gap > word_gap && !text.ends_with(' ') {
                text.push(' ');
            }
        }
        text.push_str(&span.text);
        previous_right = Some(span.bbox.x1);
        previous_size = span.font_size;
    }

    Some(TextLine { text: text.trim().to_owned(), bbox, spans })
}
