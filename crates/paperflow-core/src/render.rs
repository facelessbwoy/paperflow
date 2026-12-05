use crate::layout::tables::escape_cell;
use crate::{
    layout::lists::{parse_list_item, ListKind},
    model::{AssetSummary, ConversionWarning, ImageAsset, TableData, TextBlock},
};

pub(crate) fn render_block(block: &TextBlock) -> String {
    let text = styled_text(block);
    if let Some(item) = parse_list_item(&text) {
        return match item.kind {
            ListKind::Unordered => format!("- {}", item.body),
            ListKind::Ordered => format!("{} {}", item.marker, item.body),
        };
    }
    match block.heading {
        Some(level) => format!("{} {}", level.markdown(), text.trim()),
        None => text.trim().to_owned(),
    }
}

pub(crate) fn render_table(
    table: &TableData,
    warnings: &mut Vec<ConversionWarning>,
    page: usize,
) -> String {
    if table.irregular || table.rows.is_empty() || table.rows.iter().any(|row| row.is_empty()) {
        warnings.push(crate::warnings::warning(
            crate::model::WarningCode::TableFallback,
            Some(page),
            "Table geometry was irregular; preserved as tab-separated text.",
        ));
        let fallback = table
            .rows
            .iter()
            .map(|row| {
                row.iter()
                    .map(|cell| cell.text.as_deref().unwrap_or("[missing]"))
                    .collect::<Vec<_>>()
                    .join("\t")
            })
            .collect::<Vec<_>>()
            .join("\n");
        return table
            .caption
            .as_ref()
            .map(|caption| format!("*{}*\n\n{}", caption, fallback))
            .unwrap_or(fallback);
    }
    let columns = table.rows.iter().map(Vec::len).max().unwrap_or(0);
    let row = |cells: &[crate::model::TableCell]| {
        format!(
            "| {} |",
            (0..columns)
                .map(|index| cells
                    .get(index)
                    .and_then(|cell| cell.text.as_deref())
                    .map(escape_cell)
                    .unwrap_or_default())
                .collect::<Vec<_>>()
                .join(" |")
        )
    };
    let separator = format!(
        "| {} |",
        (0..columns).map(|_| "---").collect::<Vec<_>>().join(" | ")
    );
    let mut output = vec![row(&table.rows[0]), separator];
    output.extend(table.rows.iter().skip(1).map(|cells| row(cells)));
    let table_markdown = output.join("\n");
    table
        .caption
        .as_ref()
        .map(|caption| format!("*{}*\n\n{}", caption, table_markdown))
        .unwrap_or(table_markdown)
}

pub(crate) fn render_image(asset: &ImageAsset) -> String {
    let alt = asset
        .caption
        .as_deref()
        .unwrap_or("Extracted image")
        .replace(']', "\\]");
    let image = format!("![{}]({})", alt, asset.relative_path);
    asset
        .caption
        .as_ref()
        .map(|caption| format!("{}\n\n*{}*", image, caption))
        .unwrap_or(image)
}

pub(crate) fn summarize_assets(assets: &[ImageAsset]) -> Vec<AssetSummary> {
    assets
        .iter()
        .map(|asset| AssetSummary {
            page_number: asset.page_number,
            relative_path: asset.relative_path.clone(),
            mime_type: asset.mime_type.clone(),
            byte_count: asset.data.len(),
        })
        .collect()
}

fn styled_text(block: &TextBlock) -> String {
    if !block
        .lines
        .iter()
        .flat_map(|line| line.spans.iter())
        .any(|span| span.bold || span.italic)
    {
        return block.text.clone();
    }
    block
        .lines
        .iter()
        .map(styled_line)
        .collect::<Vec<_>>()
        .join(" ")
}

fn styled_line(line: &crate::model::TextLine) -> String {
    let Some(first) = line.spans.first() else {
        return String::new();
    };
    if line
        .spans
        .iter()
        .all(|span| span.bold == first.bold && span.italic == first.italic)
    {
        return format_run(&line.text, first.bold, first.italic);
    }

    let mut output = String::new();
    let mut run = String::new();
    let mut run_bold = first.bold;
    let mut run_italic = first.italic;
    let mut previous_right = None;
    for span in &line.spans {
        if let Some(right) = previous_right {
            let gap = span.bbox.x0 - right;
            let word_gap = (span.font_size * 0.20).max(0.8);
            if gap > word_gap && !run.ends_with(' ') && !span.text.chars().all(char::is_whitespace)
            {
                output.push_str(&format_run(&run, run_bold, run_italic));
                run.clear();
                output.push(' ');
            }
        }
        if span.bold != run_bold || span.italic != run_italic {
            output.push_str(&format_run(&run, run_bold, run_italic));
            run.clear();
            run_bold = span.bold;
            run_italic = span.italic;
        }
        run.push_str(&span.text);
        previous_right = Some(span.bbox.x1);
    }
    output.push_str(&format_run(&run, run_bold, run_italic));
    output.trim().to_owned()
}

fn format_run(text: &str, bold: bool, italic: bool) -> String {
    let value = text.replace('\\', "\\\\").replace('*', "\\*");
    match (bold, italic) {
        (true, true) => format!("***{}***", value),
        (true, false) => format!("**{}**", value),
        (false, true) => format!("*{}*", value),
        (false, false) => value,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{BoundingBox, TextLine, TextSpan};

    fn span(text: &str, x0: f64, x1: f64, bold: bool, italic: bool) -> TextSpan {
        TextSpan {
            text: text.into(),
            bbox: BoundingBox {
                x0,
                y0: 0.0,
                x1,
                y1: 10.0,
            },
            font_name: "Helvetica".into(),
            font_size: 10.0,
            bold,
            italic,
        }
    }

    fn block(text: &str, spans: Vec<TextSpan>) -> TextBlock {
        let bbox = BoundingBox {
            x0: 0.0,
            y0: 0.0,
            x1: 100.0,
            y1: 10.0,
        };
        TextBlock {
            text: text.into(),
            bbox,
            lines: vec![TextLine {
                text: text.into(),
                bbox,
                spans,
            }],
            heading: None,
        }
    }

    #[test]
    fn groups_adjacent_bold_glyphs_into_one_run() {
        let output = styled_text(&block(
            "Mixed",
            vec![
                span("M", 0.0, 7.0, true, false),
                span("i", 7.0, 10.0, true, false),
                span("x", 10.0, 16.0, true, false),
                span("e", 16.0, 22.0, true, false),
                span("d", 22.0, 28.0, true, false),
            ],
        ));
        assert_eq!(output, "**Mixed**");
        assert!(!output.contains("****"));
    }

    #[test]
    fn preserves_adjacent_mixed_inline_styles() {
        let output = styled_text(&block(
            "bold italic plain",
            vec![
                span("bold", 0.0, 20.0, true, false),
                span(" ", 20.0, 24.0, false, false),
                span("italic", 24.0, 48.0, false, true),
                span(" ", 48.0, 52.0, false, false),
                span("plain", 52.0, 78.0, false, false),
            ],
        ));
        assert_eq!(output, "**bold** *italic* plain");
    }
}
