use crate::model::{HeadingLevel, TextBlock, TextSpan};

pub(crate) fn infer_headings(blocks: &mut [TextBlock]) {
    let mut sizes: Vec<f64> = blocks.iter()
        .flat_map(|block| block.lines.iter()
            .flat_map(|line| line.spans.iter().map(|span| span.font_size)))
        .filter(|size| *size > 0.0)
        .collect();
    if sizes.is_empty() { return; }
    sizes.sort_by(f64::total_cmp);
    let body_size = sizes[sizes.len() / 2];

    for block in blocks {
        let spans: Vec<&TextSpan> = block.lines.iter()
            .flat_map(|line| line.spans.iter()).collect();
        if spans.is_empty() || block.text.chars().count() > 120 || block.lines.len() > 2 {
            continue;
        }
        let average_size = spans.iter().map(|span| span.font_size).sum::<f64>() / spans.len() as f64;
        let bold_ratio = spans.iter().filter(|span| span.bold).count() as f64 / spans.len() as f64;
        if average_size < body_size * 1.12 { continue; }

        block.heading = Some(if average_size >= body_size * 1.65 {
            HeadingLevel::H1
        } else if average_size >= body_size * 1.35 || bold_ratio > 0.8 {
            HeadingLevel::H2
        } else {
            HeadingLevel::H3
        });
    }
}
