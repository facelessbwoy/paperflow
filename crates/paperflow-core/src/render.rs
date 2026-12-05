use crate::{layout::lists::{parse_list_item, ListKind}, model::{AssetSummary, ConversionWarning, ImageAsset, TableData, TextBlock}};
use crate::layout::tables::escape_cell;

pub(crate) fn render_block(block: &TextBlock) -> String {
    let text = styled_text(block);
    if let Some(item) = parse_list_item(&text) {
        return match item.kind { ListKind::Unordered => format!("- {}", item.body), ListKind::Ordered => format!("{} {}", item.marker, item.body) };
    }
    match block.heading { Some(level) => format!("{} {}", level.markdown(), text.trim()), None => text.trim().to_owned() }
}

pub(crate) fn render_table(table: &TableData, warnings: &mut Vec<ConversionWarning>, page: usize) -> String {
    if table.irregular || table.rows.is_empty() || table.rows.iter().any(|row| row.is_empty()) {
        warnings.push(crate::warnings::warning(crate::model::WarningCode::TableFallback, Some(page), "Table geometry was irregular; preserved as tab-separated text."));
        let fallback = table.rows.iter().map(|row| row.iter().map(|cell| cell.text.as_deref().unwrap_or("[missing]")).collect::<Vec<_>>().join("\t")).collect::<Vec<_>>().join("\n");
        return table.caption.as_ref().map(|caption| format!("*{}*\n\n{}", caption, fallback)).unwrap_or(fallback);
    }
    let columns = table.rows.iter().map(Vec::len).max().unwrap_or(0);
    let row = |cells: &[crate::model::TableCell]| format!("| {} |", (0..columns).map(|index| cells.get(index).and_then(|cell| cell.text.as_deref()).map(escape_cell).unwrap_or_default()).collect::<Vec<_>>().join(" |"));
    let separator = format!("| {} |", (0..columns).map(|_| "---").collect::<Vec<_>>().join(" | "));
    let mut output = vec![row(&table.rows[0]), separator];
    output.extend(table.rows.iter().skip(1).map(|cells| row(cells)));
    let table_markdown = output.join("\n");
    table.caption.as_ref().map(|caption| format!("*{}*\n\n{}", caption, table_markdown)).unwrap_or(table_markdown)
}

pub(crate) fn render_image(asset: &ImageAsset) -> String {
    let alt = asset.caption.as_deref().unwrap_or("Extracted image").replace(']', "\\]");
    let image = format!("![{}]({})", alt, asset.relative_path);
    asset.caption.as_ref().map(|caption| format!("{}\n\n*{}*", image, caption)).unwrap_or(image)
}

pub(crate) fn summarize_assets(assets: &[ImageAsset]) -> Vec<AssetSummary> {
    assets.iter().map(|asset| AssetSummary { page_number: asset.page_number, relative_path: asset.relative_path.clone(), mime_type: asset.mime_type.clone(), byte_count: asset.data.len() }).collect()
}

fn styled_text(block: &TextBlock) -> String {
    if !block.lines.iter().flat_map(|line| line.spans.iter()).any(|span| span.bold || span.italic) { return block.text.clone(); }
    block.lines.iter().map(|line| {
        let mut output = String::new();
        let mut previous_right = None;
        for span in &line.spans {
            if let Some(right) = previous_right {
                if span.bbox.x0 - right > (span.font_size * 0.12).max(0.45) && !output.ends_with(' ') { output.push(' '); }
            }
            let mut value = span.text.replace('\\', "\\\\").replace('*', "\\*");
            if span.bold { value = format!("**{}**", value); }
            if span.italic { value = format!("*{}*", value); }
            output.push_str(&value);
            previous_right = Some(span.bbox.x1);
        }
        output.trim().to_owned()
    }).collect::<Vec<_>>().join(" ")
}
