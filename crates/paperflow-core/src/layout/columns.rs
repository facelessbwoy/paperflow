use crate::model::{TextBlock, TextSpan};
#[cfg(test)]
use crate::model::TextLine;
use super::lines::group_spans_into_lines;
use super::blocks::group_lines_into_blocks;
use super::headings::infer_headings;

#[cfg(test)]
#[derive(Clone, Copy)]
enum Axis { X, Y }

#[cfg(test)]
struct Cut {
    axis: Axis,
    position: f64,
    score: f64,
}


pub(crate) fn build_page_blocks_from_spans(
    spans: &[TextSpan], page_width: f64, body_size: Option<f64>, body_family: Option<&str>,
) -> Vec<TextBlock> {
    let mut regions = Vec::new();
    xy_cut_spans(spans.to_vec(), 0, &mut regions, page_width, body_size.unwrap_or(10.0));
    let mut blocks = Vec::new();
    for region in regions {
        blocks.extend(group_lines_into_blocks(group_spans_into_lines(&region, page_width)));
    }
    infer_headings(&mut blocks, body_size, body_family);
    blocks
}

fn xy_cut_spans(spans: Vec<TextSpan>, depth: usize, output: &mut Vec<Vec<TextSpan>>, page_width: f64, body_size: f64) {
    if spans.len() < 12 || depth >= 18 {
        if !spans.is_empty() { output.push(spans); }
        return;
    }
    if let Some((gap, position)) = largest_gap(spans.iter().map(|s| (s.bbox.x0, s.bbox.x1)).collect()) {
        let left = spans.iter().filter(|s| s.bbox.x1 <= position).count();
        let right = spans.iter().filter(|s| s.bbox.x0 >= position).count();
        if gap >= (page_width * 0.012).max(5.0) && left >= 8 && right >= 8 {
            let (a, b): (Vec<_>, Vec<_>) = spans.iter().cloned().partition(|s| s.bbox.x1 <= position);
            if !a.is_empty() && !b.is_empty() {
                xy_cut_spans(a, depth + 1, output, page_width, body_size);
                xy_cut_spans(b, depth + 1, output, page_width, body_size);
                return;
            }
        }
    }
    if let Some((gap, position)) = largest_gap(spans.iter().map(|s| (s.bbox.y0, s.bbox.y1)).collect()) {
        let top = spans.iter().filter(|s| s.bbox.y1 <= position).count();
        let bottom = spans.iter().filter(|s| s.bbox.y0 >= position).count();
        if gap >= (body_size * 0.85).max(6.0) && top >= 3 && bottom >= 3 {
            let (a, b): (Vec<_>, Vec<_>) = spans.iter().cloned().partition(|s| s.bbox.y1 <= position);
            if !a.is_empty() && !b.is_empty() {
                xy_cut_spans(a, depth + 1, output, page_width, body_size);
                xy_cut_spans(b, depth + 1, output, page_width, body_size);
                return;
            }
        }
    }
    output.push(spans);
}

/// Segment a page recursively at whitespace gutters (XY-Cut). Each leaf is
/// converted independently so columns, sidebars and full-width bands cannot
/// be merged into the same paragraph.
#[cfg(test)]
pub(crate) fn build_page_blocks(
    lines: Vec<TextLine>,
    page_width: f64,
    body_size: Option<f64>,
    body_family: Option<&str>,
) -> Vec<TextBlock> {
    let mut regions = Vec::new();
    xy_cut(lines, 0, &mut regions, page_width);
    let mut blocks = Vec::new();
    for region in regions {
        blocks.extend(group_lines_into_blocks(region));
    }
    infer_headings(&mut blocks, body_size, body_family);
    blocks
}

#[cfg(test)]
fn xy_cut(lines: Vec<TextLine>, depth: usize, output: &mut Vec<Vec<TextLine>>, page_width: f64) {
    if lines.len() <= 1 || depth >= 16 {
        if !lines.is_empty() { output.push(lines); }
        return;
    }

    let Some(cut) = best_cut(&lines, page_width) else {
        output.push(lines);
        return;
    };

    let (first, second): (Vec<_>, Vec<_>) = lines.into_iter().partition(|line| match cut.axis {
        Axis::X => line.bbox.x1 <= cut.position,
        Axis::Y => line.bbox.y1 <= cut.position,
    });

    if first.is_empty() || second.is_empty() {
        output.push(first.into_iter().chain(second).collect());
        return;
    }

    // XY-Cut traversal order is the reading order: left before right for a
    // vertical cut, and top before bottom for a horizontal cut.
    let _ = cut.score;
    xy_cut(first, depth + 1, output, page_width);
    xy_cut(second, depth + 1, output, page_width);
}

#[cfg(test)]
fn best_cut(lines: &[TextLine], page_width: f64) -> Option<Cut> {
    let min_x = lines.iter().map(|l| l.bbox.x0).fold(f64::INFINITY, f64::min);
    let max_x = lines.iter().map(|l| l.bbox.x1).fold(f64::NEG_INFINITY, f64::max);
    let min_y = lines.iter().map(|l| l.bbox.y0).fold(f64::INFINITY, f64::min);
    let max_y = lines.iter().map(|l| l.bbox.y1).fold(f64::NEG_INFINITY, f64::max);
    let width = (max_x - min_x).max(1.0);
    let height = (max_y - min_y).max(1.0);

    let x_gap = largest_gap(lines.iter().map(|l| (l.bbox.x0, l.bbox.x1)).collect());
    let y_gap = largest_gap(lines.iter().map(|l| (l.bbox.y0, l.bbox.y1)).collect());

    // Prefer a stable column gutter before paragraph-sized horizontal gaps.
    // Full-width lines (titles, captions, footers) bridge the gutter and force
    // a horizontal cut first, naturally isolating those page bands.
    if let Some((gap, position)) = x_gap {
        let threshold = (width * 0.012).max((page_width * 0.006).max(3.0));
        if gap >= threshold {
            let left_count = lines.iter().filter(|line| line.bbox.x1 <= position).count();
            let right_count = lines.iter().filter(|line| line.bbox.x0 >= position).count();
            if left_count >= 2 && right_count >= 2 {
                return Some(Cut { axis: Axis::X, position, score: gap / width });
            }
        }
    }

    if let Some((gap, position)) = y_gap {
        let threshold = (height * 0.018).max(7.0);
        if gap >= threshold {
            return Some(Cut { axis: Axis::Y, position, score: gap / height });
        }
    }
    None
}

/// Return the largest empty interval between merged projections.
fn largest_gap(mut intervals: Vec<(f64, f64)>) -> Option<(f64, f64)> {
    if intervals.len() < 2 { return None; }
    intervals.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut merged: Vec<(f64, f64)> = Vec::new();
    for (start, end) in intervals {
        if let Some(last) = merged.last_mut() {
            let last: &mut (f64, f64) = last;
            if start <= last.1 {
                last.1 = last.1.max(end);
                continue;
            }
        }
        merged.push((start, end));
    }
    merged.windows(2)
        .map(|pair| (pair[1].0 - pair[0].1, (pair[1].0 + pair[0].1) / 2.0))
        .max_by(|a, b| a.0.total_cmp(&b.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{BoundingBox, TextSpan};

    fn line(text: &str, x0: f64, y0: f64, x1: f64, y1: f64) -> TextLine {
        TextLine {
            text: text.into(),
            bbox: BoundingBox { x0, y0, x1, y1 },
            spans: vec![TextSpan {
                text: text.into(),
                bbox: BoundingBox { x0, y0, x1, y1 },
                font_name: "Test-Regular".into(),
                font_size: 10.0,
                bold: false,
                italic: false,
            }],
        }
    }

    #[test]
    fn recursively_orders_columns_and_horizontal_regions() {
        let lines = vec![
            line("left top", 10.0, 20.0, 90.0, 30.0),
            line("left lower", 10.0, 60.0, 90.0, 70.0),
            line("right top", 110.0, 20.0, 190.0, 30.0),
            line("right lower", 110.0, 60.0, 190.0, 70.0),
        ];
        let blocks = build_page_blocks(lines, 200.0, Some(10.0), Some("serif"));
        let joined = blocks.iter().map(|b| b.text.as_str()).collect::<Vec<_>>();
        assert_eq!(joined, vec!["left top", "left lower", "right top", "right lower"]);
    }

    #[test]
    fn full_width_band_is_read_before_two_columns() {
        let lines = vec![
            line("full width title", 10.0, 0.0, 190.0, 10.0),
            line("left", 10.0, 30.0, 80.0, 40.0),
            line("left next", 10.0, 43.0, 80.0, 53.0),
            line("right", 110.0, 30.0, 180.0, 40.0),
            line("right next", 110.0, 43.0, 180.0, 53.0),
        ];
        let blocks = build_page_blocks(lines, 200.0, Some(10.0), Some("serif"));
        assert_eq!(blocks[0].text, "full width title");
        assert!(blocks.iter().position(|b| b.text.contains("left next"))
            < blocks.iter().position(|b| b.text.contains("right")));
    }
}
