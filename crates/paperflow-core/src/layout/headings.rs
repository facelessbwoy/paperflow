use crate::model::{HeadingLevel, TextBlock, TextSpan};
use std::collections::HashMap;

/// Calculate a character-weighted mode of font size across the full document.
pub(crate) fn document_body_size(spans: &[TextSpan]) -> Option<f64> {
    let mut buckets: HashMap<i64, usize> = HashMap::new();
    for span in spans.iter().filter(|span| span.font_size > 0.0) {
        let bucket = (span.font_size * 2.0).round() as i64;
        *buckets.entry(bucket).or_default() += span.text.chars().count().max(1);
    }
    buckets
        .into_iter()
        .max_by_key(|(_, weight)| *weight)
        .map(|(bucket, _)| bucket as f64 / 2.0)
}

/// Calculate the character-weighted dominant font family for body text.
pub(crate) fn document_body_family(spans: &[TextSpan]) -> Option<String> {
    let mut families: HashMap<String, usize> = HashMap::new();
    for span in spans {
        *families
            .entry(normalized_family(&span.font_name))
            .or_default() += span.text.chars().count().max(1);
    }
    families
        .into_iter()
        .max_by_key(|(_, weight)| *weight)
        .map(|(family, _)| family)
}

/// Infer headings using a character-weighted document body-size baseline and
/// multiple independent typographic/structural signals.
pub(crate) fn infer_headings(
    blocks: &mut [TextBlock],
    body_size: Option<f64>,
    body_family: Option<&str>,
) {
    let Some(body_size) = body_size.filter(|size| *size > 0.0) else {
        return;
    };
    if blocks.is_empty() {
        return;
    }

    let mut typical_gaps = Vec::new();
    for pair in blocks.windows(2) {
        let gap = pair[1].bbox.y0 - pair[0].bbox.y1;
        if gap >= 0.0 && horizontally_related(&pair[0], &pair[1]) {
            typical_gaps.push(gap);
        }
    }
    typical_gaps.sort_by(f64::total_cmp);
    let normal_gap = typical_gaps
        .get(typical_gaps.len() / 2)
        .copied()
        .unwrap_or(0.0);

    for index in 0..blocks.len() {
        let spans: Vec<&TextSpan> = blocks[index]
            .lines
            .iter()
            .flat_map(|line| line.spans.iter())
            .collect();
        let text = blocks[index].text.trim();
        if spans.is_empty()
            || text.is_empty()
            || text.chars().count() > 150
            || blocks[index].lines.len() > 3
        {
            continue;
        }

        let char_weight = spans
            .iter()
            .map(|span| span.text.chars().count().max(1))
            .sum::<usize>() as f64;
        let average_size = spans
            .iter()
            .map(|span| span.font_size * span.text.chars().count().max(1) as f64)
            .sum::<f64>()
            / char_weight;
        let bold_ratio = spans.iter().filter(|span| span.bold).count() as f64 / spans.len() as f64;
        let italic_ratio =
            spans.iter().filter(|span| span.italic).count() as f64 / spans.len() as f64;

        let mut family_counts: HashMap<String, usize> = HashMap::new();
        for span in &spans {
            let family = normalized_family(&span.font_name);
            *family_counts.entry(family).or_default() += span.text.chars().count().max(1);
        }
        let dominant_family = family_counts
            .into_iter()
            .max_by_key(|(_, count)| *count)
            .map(|(family, _)| family);
        let family_is_distinct = match (dominant_family.as_deref(), body_family) {
            (Some(candidate), Some(body)) => candidate != body,
            _ => false,
        };

        let previous_gap = blocks[..index]
            .iter()
            .rev()
            .find(|previous| horizontally_related(previous, &blocks[index]))
            .map(|previous| (blocks[index].bbox.y0 - previous.bbox.y1).max(0.0))
            .unwrap_or(0.0);
        let paragraph_lead_in = text.ends_with(':')
            && blocks.get(index + 1).is_some_and(|next| {
                next.text
                    .chars()
                    .find(|character| character.is_alphabetic())
                    .is_some_and(char::is_lowercase)
                    && (next.bbox.y0 - blocks[index].bbox.y1).max(0.0)
                        <= (normal_gap * 1.35).max(8.0)
            });
        let whitespace_signal = normal_gap > 0.0 && previous_gap > normal_gap * 1.45;
        let structural_signal = (looks_structural(text)
            || (bold_ratio >= 0.65 && text.split_whitespace().count() <= 8))
            && text.split_whitespace().count() <= 14
            && !text
                .chars()
                .last()
                .is_some_and(|c| matches!(c, '.' | ',' | ';'))
            && !paragraph_lead_in;

        let scale = average_size / body_size;
        let mut score = 0.0;
        if scale >= 1.15 {
            score += 2.0;
        }
        if bold_ratio >= 0.65 {
            score += 2.0;
        }
        if italic_ratio >= 0.65 {
            score += 0.5;
        }
        if family_is_distinct {
            score += 0.5;
        }
        if whitespace_signal {
            score += 1.0;
        }
        if structural_signal {
            score += 1.5;
        }

        // Avoid promoting ordinary bold emphasis inside a sentence.
        let sentence_like = text.split_whitespace().count() > 16 || text.ends_with('.');
        if sentence_like || score < 2.5 {
            continue;
        }

        // Map progressively smaller typographic hierarchy to Markdown H1-H6.
        // Strong structural/bold signals still allow body-sized section labels to
        // become H6, while ordinary paragraph emphasis remains unclassified.
        let level = if scale >= 1.85 && score >= 3.5 {
            HeadingLevel::H1
        } else if scale >= 1.60 && score >= 3.0 {
            HeadingLevel::H2
        } else if scale >= 1.40 && score >= 2.8 {
            HeadingLevel::H3
        } else if scale >= 1.25 && score >= 2.6 {
            HeadingLevel::H4
        } else if scale >= 1.10 && score >= 2.5 {
            HeadingLevel::H5
        } else if score >= 3.0
            && structural_signal
            && (whitespace_signal || text.ends_with(':') || has_explicit_section_marker(text))
        {
            // Strong section labels remain meaningful headings even when their
            // font size is close to body text.
            HeadingLevel::H2
        } else if score >= 3.0 && (bold_ratio >= 0.65 || structural_signal) {
            HeadingLevel::H6
        } else {
            continue;
        };
        blocks[index].heading = Some(level);
    }
}

fn horizontally_related(a: &TextBlock, b: &TextBlock) -> bool {
    let overlap = (a.bbox.x1.min(b.bbox.x1) - a.bbox.x0.max(b.bbox.x0)).max(0.0);
    let narrower = a.bbox.width().min(b.bbox.width()).max(1.0);
    overlap / narrower >= 0.35
}

fn normalized_family(name: &str) -> String {
    let lower = name.to_ascii_lowercase();
    if lower.contains("sans") || lower.contains("arial") || lower.contains("helvetica") {
        "sans".to_owned()
    } else if lower.contains("display") {
        "display".to_owned()
    } else if lower.contains("serif") || lower.contains("times") {
        "serif".to_owned()
    } else {
        lower
            .split(['-', '_', '+'])
            .next()
            .unwrap_or(&lower)
            .to_owned()
    }
}

fn looks_structural(text: &str) -> bool {
    let trimmed = text.trim();
    let lower = trimmed.to_ascii_lowercase();
    let words = trimmed.split_whitespace().count();
    let numbered = trimmed.chars().next().is_some_and(|c| c.is_ascii_digit())
        && (trimmed.contains('.') || trimmed.contains(')'));
    let chapter = lower.starts_with("chapter ") || lower.starts_with("section ");
    let roman = [
        "i.", "ii.", "iii.", "iv.", "v.", "vi.", "vii.", "viii.", "ix.", "x.",
    ]
    .iter()
    .any(|prefix| lower.starts_with(prefix));
    numbered
        || chapter
        || roman
        || (words <= 8
            && !trimmed
                .chars()
                .last()
                .is_some_and(|c| matches!(c, '.' | ',' | ';' | ':')))
}

fn has_explicit_section_marker(text: &str) -> bool {
    let trimmed = text.trim().to_ascii_lowercase();
    trimmed.starts_with("chapter ")
        || trimmed.starts_with("section ")
        || trimmed
            .chars()
            .next()
            .is_some_and(|character| character.is_ascii_digit())
        || [
            "i.", "ii.", "iii.", "iv.", "v.", "vi.", "vii.", "viii.", "ix.", "x.",
        ]
        .iter()
        .any(|prefix| trimmed.starts_with(prefix))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{BoundingBox, TextLine};

    fn block(text: &str, y: f64, size: f64, bold: bool) -> TextBlock {
        let bbox = BoundingBox {
            x0: 10.0,
            y0: y,
            x1: 10.0 + text.len() as f64 * size * 0.5,
            y1: y + size,
        };
        let span = TextSpan {
            text: text.into(),
            bbox,
            font_name: "Test-Sans".into(),
            font_size: size,
            bold,
            italic: false,
        };
        TextBlock {
            text: text.into(),
            bbox,
            lines: vec![TextLine {
                text: text.into(),
                bbox,
                spans: vec![span],
            }],
            heading: None,
        }
    }

    #[test]
    fn promotes_bold_body_sized_structural_subheading() {
        let mut blocks = vec![
            block("A paragraph of ordinary body copy.", 0.0, 10.0, false),
            block("New capital:", 24.0, 10.0, true),
            block("More ordinary body copy follows here.", 44.0, 10.0, false),
        ];
        infer_headings(&mut blocks, Some(10.0), Some("serif"));
        assert_eq!(blocks[1].heading, Some(HeadingLevel::H2));
    }

    #[test]
    fn promotes_large_typographic_heading() {
        let mut blocks = vec![
            block("Body paragraph text goes here.", 0.0, 10.0, false),
            block("Development and launch", 28.0, 18.0, true),
        ];
        infer_headings(&mut blocks, Some(10.0), Some("sans"));
        assert!(blocks[1].heading.is_some());
    }

    #[test]
    fn rejects_bold_paragraph_lead_in() {
        let mut blocks = vec![
            block("Important:", 0.0, 10.0, true),
            block(
                "this sentence continues as ordinary body text.",
                14.0,
                10.0,
                false,
            ),
        ];
        infer_headings(&mut blocks, Some(10.0), Some("sans"));
        assert_eq!(blocks[0].heading, None);
    }

    #[test]
    fn preserves_all_six_heading_levels() {
        let mut blocks = vec![
            block("Level one", 0.0, 20.0, true),
            block("Level two", 36.0, 17.0, true),
            block("Level three", 68.0, 15.0, true),
            block("Level four", 98.0, 13.0, true),
            block("Level five", 126.0, 11.0, true),
            block("Level six", 150.0, 10.0, true),
        ];
        infer_headings(&mut blocks, Some(10.0), Some("serif"));
        let levels: Vec<_> = blocks.iter().filter_map(|block| block.heading).collect();
        assert_eq!(
            levels,
            vec![
                HeadingLevel::H1,
                HeadingLevel::H2,
                HeadingLevel::H3,
                HeadingLevel::H4,
                HeadingLevel::H5,
                HeadingLevel::H6,
            ]
        );
    }
}
