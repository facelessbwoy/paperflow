use crate::model::{TextBlock, TextLine};
use super::blocks::group_lines_into_blocks;
use super::headings::infer_headings;

/// Build blocks independently inside each column so lines from opposite
/// columns can never interrupt one another's paragraph grouping.
pub(crate) fn build_page_blocks(lines: Vec<TextLine>, page_width: f64) -> Vec<TextBlock> {
    if lines.len() < 3 || page_width <= 0.0 {
        let mut blocks = group_lines_into_blocks(lines);
        infer_headings(&mut blocks);
        return blocks;
    }

    let wide_threshold = page_width * 0.68;
    let mut wide_lines = Vec::new();
    let mut body_lines = Vec::new();
    for line in lines {
        if line.bbox.width() >= wide_threshold {
            wide_lines.push(line);
        } else {
            body_lines.push(line);
        }
    }

    let mut columns: Vec<Vec<TextLine>> = Vec::new();
    if let Some(split) = find_column_split(&body_lines, page_width) {
        let (left, right): (Vec<_>, Vec<_>) = body_lines.into_iter()
            .partition(|line| line.bbox.x0 < split);
        if left.len() >= 2 && right.len() >= 2 {
            columns.push(left);
            columns.push(right);
        } else {
            columns.push(left.into_iter().chain(right).collect());
        }
    } else {
        columns.push(body_lines);
    }

    let mut blocks = Vec::new();
    for column in columns {
        blocks.extend(group_lines_into_blocks(column));
    }
    blocks.extend(group_lines_into_blocks(wide_lines));
    infer_headings(&mut blocks);
    order_reading_blocks(&mut blocks, page_width);
    blocks
}

/// Find the largest stable gap between line starts. Ordinary indentation and
/// short lines create smaller gaps; a column gutter is a substantial fraction
/// of the page width.
fn find_column_split(lines: &[TextLine], page_width: f64) -> Option<f64> {
    if lines.len() < 4 { return None; }
    let mut starts: Vec<f64> = lines.iter().map(|line| line.bbox.x0).collect();
    starts.sort_by(f64::total_cmp);
    let candidate = starts.windows(2)
        .map(|pair| (pair[1] - pair[0], (pair[0] + pair[1]) / 2.0))
        .max_by(|a, b| a.0.total_cmp(&b.0))?;
    (candidate.0 >= page_width * 0.12).then_some(candidate.1)
}

/// Full-width blocks divide a page into vertical regions. Within each region,
/// read the left column top-to-bottom, then the right column top-to-bottom.
fn order_reading_blocks(blocks: &mut [TextBlock], page_width: f64) {
    if blocks.len() < 3 { return; }
    let min_x = blocks.iter().map(|block| block.bbox.x0).fold(f64::INFINITY, f64::min);
    let wide_threshold = page_width * 0.68;
    let mut vertically_sorted = blocks.to_vec();
    vertically_sorted.sort_by(|a, b| a.bbox.y0.total_cmp(&b.bbox.y0));

    let mut ordered = Vec::with_capacity(blocks.len());
    let mut region = Vec::new();
    for block in vertically_sorted {
        if block.bbox.width() >= wide_threshold {
            flush_region(&mut region, &mut ordered, min_x, page_width);
            ordered.push(block);
        } else {
            region.push(block);
        }
    }
    flush_region(&mut region, &mut ordered, min_x, page_width);
    for (target, item) in blocks.iter_mut().zip(ordered) { *target = item; }
}

fn flush_region(region: &mut Vec<TextBlock>, ordered: &mut Vec<TextBlock>, min_x: f64, page_width: f64) {
    region.sort_by(|a, b| {
        let a_column = usize::from(a.bbox.x0 >= min_x + page_width / 2.0);
        let b_column = usize::from(b.bbox.x0 >= min_x + page_width / 2.0);
        a_column.cmp(&b_column).then_with(|| a.bbox.y0.total_cmp(&b.bbox.y0))
    });
    ordered.append(region);
}
