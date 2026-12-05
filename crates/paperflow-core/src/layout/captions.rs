use crate::model::{BoundingBox, TextBlock};

pub(crate) fn associate_caption(
    object: BoundingBox,
    blocks: &[TextBlock],
) -> Option<(usize, String)> {
    blocks
        .iter()
        .enumerate()
        .filter_map(|(index, block)| {
            let text = block.text.trim();
            if text.is_empty() || text.len() > 180 {
                return None;
            }
            let horizontal_overlap = (object.x1.min(block.bbox.x1) - object.x0.max(block.bbox.x0))
                .max(0.0)
                / object.width().min(block.bbox.width()).max(1.0);
            let adjacent = (block.bbox.y0 >= object.y1 && block.bbox.y0 - object.y1 <= 30.0)
                || (object.y0 >= block.bbox.y1 && object.y0 - block.bbox.y1 <= 30.0);
            let labelled = text.to_ascii_lowercase().starts_with("figure ")
                || text.to_ascii_lowercase().starts_with("fig. ")
                || text.to_ascii_lowercase().starts_with("table ");
            (adjacent && horizontal_overlap >= 0.45 && labelled).then_some((index, text.to_owned()))
        })
        .min_by_key(|(index, _)| *index)
}
