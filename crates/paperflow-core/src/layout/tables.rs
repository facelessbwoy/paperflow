use crate::model::{BoundingBox, TableCell, TableData};

pub(crate) fn normalize_table(
    bbox: BoundingBox,
    rows: Vec<Vec<(Option<String>, Option<BoundingBox>)>>,
) -> TableData {
    let width = rows.iter().map(Vec::len).max().unwrap_or(0);
    let irregular = width == 0
        || rows.len() < 2
        || rows
            .iter()
            .any(|row| row.len() != width || row.iter().any(|(text, _)| text.is_none()));
    let rows = rows
        .into_iter()
        .enumerate()
        .map(|(row_index, row)| {
            row.into_iter()
                .enumerate()
                .map(|(column, (text, cell_bbox))| TableCell {
                    text: text
                        .map(|value| value.trim().replace('\n', " "))
                        .filter(|value| !value.is_empty()),
                    row: row_index,
                    column,
                    bbox: cell_bbox,
                })
                .collect()
        })
        .collect();
    TableData {
        bbox,
        rows,
        irregular,
        caption: None,
    }
}

pub(crate) fn overlaps(a: BoundingBox, b: BoundingBox) -> bool {
    a.intersection(b)
        .is_some_and(|intersection| intersection.area() / a.area().max(1.0) >= 0.20)
}

pub(crate) fn escape_cell(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace('|', "\\|")
        .replace('\n', "<br>")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn normalizes_rows_and_escapes_pipes() {
        let table = normalize_table(
            BoundingBox {
                x0: 0.0,
                y0: 0.0,
                x1: 100.0,
                y1: 50.0,
            },
            vec![
                vec![(Some("A|B".into()), None), (Some("C".into()), None)],
                vec![(Some("1".into()), None), (Some("2".into()), None)],
            ],
        );
        assert!(!table.irregular);
        assert_eq!(
            escape_cell(table.rows[0][0].text.as_deref().unwrap()),
            "A\\|B"
        );
    }
}
