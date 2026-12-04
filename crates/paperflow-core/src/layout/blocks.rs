use crate::model::{TextBlock, TextLine};

pub(crate) fn group_lines_into_blocks(mut lines: Vec<TextLine>) -> Vec<TextBlock> {
    lines.sort_by(|a, b| a.bbox.y0.total_cmp(&b.bbox.y0)
        .then_with(|| a.bbox.x0.total_cmp(&b.bbox.x0)));
    let mut blocks: Vec<TextBlock> = Vec::new();

    for line in lines {
        let append = blocks.last().is_some_and(|block| {
            let previous = block.lines.last().expect("blocks always contain a line");
            let vertical_gap = line.bbox.y0 - previous.bbox.y1;
            let aligned = (line.bbox.x0 - previous.bbox.x0).abs() < 28.0;
            let previous_size = average_size(previous);
            let current_size = average_size(&line);
            let same_scale = (previous_size - current_size).abs()
                <= previous_size.max(current_size) * 0.22;
            vertical_gap >= -2.0
                && vertical_gap <= 1.8 * current_size.max(10.0)
                && aligned
                && same_scale
        });

        if append {
            let block = blocks.last_mut().expect("block exists");
            let next_starts_lowercase = line.text.chars().find(|c| c.is_alphabetic()).is_some_and(char::is_lowercase);
            if block.text.ends_with('-') && next_starts_lowercase {
                block.text.pop();
                block.text.push_str(&line.text);
            } else {
                block.text.push(' ');
                block.text.push_str(&line.text);
            }
            block.bbox = block.bbox.union(line.bbox);
            block.lines.push(line);
        } else {
            blocks.push(TextBlock {
                text: line.text.clone(),
                bbox: line.bbox,
                lines: vec![line],
                heading: None,
            });
        }
    }
    blocks
}

fn average_size(line: &TextLine) -> f64 {
    line.spans.iter().map(|span| span.font_size).sum::<f64>()
        / line.spans.len().max(1) as f64
}
