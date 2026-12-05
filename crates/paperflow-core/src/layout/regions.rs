#[cfg(test)]
use crate::model::BoundingBox;
use crate::model::TextLine;

/// Partition already reconstructed lines into reading-order regions.
///
/// Layout analysis deliberately happens before paragraph grouping: lines from a
/// sidebar or adjacent column cannot be joined into a paragraph belonging to a
/// different region. Full-width bands are emitted before the column regions
/// below them, then clear vertical gutters are traversed left-to-right.
pub(crate) fn partition_lines(lines: Vec<TextLine>, page_width: f64) -> Vec<Vec<TextLine>> {
    order_region(lines, page_width, 0)
}

fn order_region(mut lines: Vec<TextLine>, page_width: f64, depth: usize) -> Vec<Vec<TextLine>> {
    if lines.len() <= 1 || depth >= 20 {
        if lines.is_empty() {
            return Vec::new();
        }
        lines.sort_by(line_order);
        return vec![lines];
    }

    // Full-width lines are page bands rather than members of either column.
    // Splitting them out first prevents a masthead, callout, or section lead
    // from being merged into the first narrow region below it.
    if let Some(index) = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| line.bbox.width() >= page_width * 0.68)
        .min_by(|(_, a), (_, b)| a.bbox.y0.total_cmp(&b.bbox.y0))
        .map(|(index, _)| index)
    {
        let band = lines.swap_remove(index);
        let mut before = Vec::new();
        let mut after = Vec::new();
        for line in lines {
            if line.bbox.y1 <= band.bbox.y0 {
                before.push(line);
            } else {
                after.push(line);
            }
        }
        let mut output = order_region(before, page_width, depth + 1);
        output.push(vec![band]);
        output.extend(order_region(after, page_width, depth + 1));
        return output;
    }

    if let Some((gap, position)) =
        largest_gap(lines.iter().map(|line| (line.bbox.x0, line.bbox.x1)))
    {
        let threshold = (page_width * 0.018).max(8.0);
        let left_count = lines.iter().filter(|line| line.bbox.x1 <= position).count();
        let right_count = lines.iter().filter(|line| line.bbox.x0 >= position).count();
        if gap >= threshold && left_count > 0 && right_count > 0 {
            let (left, right): (Vec<_>, Vec<_>) = lines
                .iter()
                .cloned()
                .partition(|line| line.bbox.x1 <= position);
            if !left.is_empty() && !right.is_empty() {
                let mut output = order_region(left, page_width, depth + 1);
                output.extend(order_region(right, page_width, depth + 1));
                return output;
            }
        }
    }

    if let Some((gap, position)) =
        largest_gap(lines.iter().map(|line| (line.bbox.y0, line.bbox.y1)))
    {
        let median_height = median(lines.iter().map(|line| line.bbox.height()));
        let threshold = (median_height * 1.35).max(8.0);
        let top_count = lines.iter().filter(|line| line.bbox.y1 <= position).count();
        let bottom_count = lines.iter().filter(|line| line.bbox.y0 >= position).count();
        if gap >= threshold && top_count > 0 && bottom_count > 0 {
            let (top, bottom): (Vec<_>, Vec<_>) = lines
                .iter()
                .cloned()
                .partition(|line| line.bbox.y1 <= position);
            if !top.is_empty() && !bottom.is_empty() {
                let mut output = order_region(top, page_width, depth + 1);
                output.extend(order_region(bottom, page_width, depth + 1));
                return output;
            }
        }
    }

    lines.sort_by(line_order);
    vec![lines]
}

fn line_order(a: &TextLine, b: &TextLine) -> std::cmp::Ordering {
    a.bbox
        .y0
        .total_cmp(&b.bbox.y0)
        .then_with(|| a.bbox.x0.total_cmp(&b.bbox.x0))
}

fn largest_gap<I>(intervals: I) -> Option<(f64, f64)>
where
    I: IntoIterator<Item = (f64, f64)>,
{
    let mut intervals: Vec<_> = intervals.into_iter().collect();
    if intervals.len() < 2 {
        return None;
    }
    intervals.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut merged: Vec<(f64, f64)> = Vec::new();
    for (start, end) in intervals {
        if let Some(last) = merged.last_mut() {
            if start <= last.1 {
                last.1 = last.1.max(end);
                continue;
            }
        }
        merged.push((start, end));
    }
    merged
        .windows(2)
        .map(|pair| (pair[1].0 - pair[0].1, (pair[1].0 + pair[0].1) / 2.0))
        .max_by(|a, b| a.0.total_cmp(&b.0))
}

fn median<I>(values: I) -> f64
where
    I: IntoIterator<Item = f64>,
{
    let mut values: Vec<_> = values.into_iter().collect();
    if values.is_empty() {
        return 0.0;
    }
    values.sort_by(f64::total_cmp);
    values[values.len() / 2]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::TextSpan;

    fn line(text: &str, x0: f64, y0: f64, x1: f64, y1: f64) -> TextLine {
        let bbox = BoundingBox { x0, y0, x1, y1 };
        TextLine {
            text: text.into(),
            bbox,
            spans: vec![TextSpan {
                text: text.into(),
                bbox,
                font_name: "Test-Regular".into(),
                font_size: 10.0,
                bold: false,
                italic: false,
            }],
        }
    }

    #[test]
    fn isolates_full_width_band_before_columns() {
        let regions = partition_lines(
            vec![
                line("title", 10.0, 0.0, 190.0, 10.0),
                line("left one", 10.0, 30.0, 80.0, 40.0),
                line("right one", 110.0, 30.0, 180.0, 40.0),
                line("left two", 10.0, 45.0, 80.0, 55.0),
                line("right two", 110.0, 45.0, 180.0, 55.0),
            ],
            200.0,
        );
        let text: Vec<_> = regions
            .into_iter()
            .flat_map(|region| region.into_iter().map(|line| line.text))
            .collect();
        assert_eq!(
            text,
            vec!["title", "left one", "left two", "right one", "right two"]
        );
    }

    #[test]
    fn preserves_stacked_sidebar_and_main_regions() {
        let regions = partition_lines(
            vec![
                line("main top", 80.0, 0.0, 190.0, 10.0),
                line("sidebar", 10.0, 0.0, 55.0, 10.0),
                line("main bottom", 80.0, 25.0, 190.0, 35.0),
            ],
            200.0,
        );
        let text: Vec<_> = regions
            .into_iter()
            .flat_map(|region| region.into_iter().map(|line| line.text))
            .collect();
        assert_eq!(text, vec!["sidebar", "main top", "main bottom"]);
    }
}
