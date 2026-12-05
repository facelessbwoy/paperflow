use crate::model::{BoundingBox, ConversionWarning, TextBlock, WarningCode};

pub(crate) fn warning(
    code: WarningCode,
    page_number: Option<usize>,
    message: impl Into<String>,
) -> ConversionWarning {
    ConversionWarning {
        code,
        page_number,
        message: message.into(),
    }
}

pub(crate) fn normalized_region_text(text: &str) -> String {
    text.split_whitespace()
        .map(|word| word.trim_matches(|c: char| !c.is_alphanumeric()))
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
        .to_ascii_lowercase()
}

pub(crate) fn repeated_regions(pages: &[(usize, f64, Vec<TextBlock>)]) -> Vec<String> {
    let mut keys = Vec::new();
    for (page_number, height, blocks) in pages {
        let mut page_keys = Vec::new();
        for block in blocks {
            let text = normalized_region_text(&block.text);
            let words = text.split_whitespace().count();
            if text.is_empty() || words > 12 {
                continue;
            }
            let top_band = block.bbox.y0 <= height * 0.12;
            let bottom_band = block.bbox.y1 >= height * 0.88;
            if (top_band || bottom_band) && !page_keys.contains(&text) {
                page_keys.push(text);
            }
        }
        if *page_number > 0 {
            keys.extend(page_keys);
        }
    }
    keys.sort();
    keys.dedup();
    keys.into_iter()
        .filter(|key| {
            pages
                .iter()
                .filter(|(_, height, blocks)| {
                    blocks.iter().any(|b| {
                        let normalized = normalized_region_text(&b.text);
                        normalized == *key
                            && (b.bbox.y0 <= *height * 0.12 || b.bbox.y1 >= *height * 0.88)
                    })
                })
                .count()
                >= 2
        })
        .collect()
}

pub(crate) fn is_repeated_region(block: &TextBlock, page_height: f64, keys: &[String]) -> bool {
    let normalized = normalized_region_text(&block.text);
    !normalized.is_empty()
        && keys.iter().any(|key| key == &normalized)
        && (block.bbox.y0 <= page_height * 0.12 || block.bbox.y1 >= page_height * 0.88)
}

pub(crate) fn has_ambiguous_reading_order(blocks: &[TextBlock], page_width: f64) -> bool {
    blocks.windows(2).any(|pair| {
        let first = pair[0].bbox;
        let second = pair[1].bbox;
        let vertical_overlap = (first.y1.min(second.y1) - first.y0.max(second.y0)).max(0.0)
            / first.height().min(second.height()).max(1.0);
        let horizontal_gap = if first.x1 < second.x0 {
            second.x0 - first.x1
        } else if second.x1 < first.x0 {
            first.x0 - second.x1
        } else {
            0.0
        };
        vertical_overlap >= 0.35 && horizontal_gap < (page_width * 0.012).max(4.0)
    })
}

pub(crate) fn has_uncertain_caption(object: BoundingBox, blocks: &[TextBlock]) -> bool {
    blocks.iter().any(|block| {
        let text = block.text.trim();
        if text.is_empty() || text.len() > 180 {
            return false;
        }
        let horizontal_overlap = (object.x1.min(block.bbox.x1) - object.x0.max(block.bbox.x0))
            .max(0.0)
            / object.width().min(block.bbox.width()).max(1.0);
        let adjacent = (block.bbox.y0 >= object.y1 && block.bbox.y0 - object.y1 <= 30.0)
            || (object.y0 >= block.bbox.y1 && object.y0 - block.bbox.y1 <= 30.0);
        let lower = text.to_ascii_lowercase();
        let labelled = lower.starts_with("figure ")
            || lower.starts_with("fig. ")
            || lower.starts_with("table ");
        adjacent && horizontal_overlap >= 0.45 && !labelled
    })
}
