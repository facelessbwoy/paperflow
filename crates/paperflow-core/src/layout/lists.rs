#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ListKind {
    Unordered,
    Ordered,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ListItem {
    pub kind: ListKind,
    pub marker: String,
    pub body: String,
}

pub(crate) fn parse_list_item(text: &str) -> Option<ListItem> {
    let trimmed = text.trim_start();
    let split = trimmed.find(char::is_whitespace)?;
    let marker = &trimmed[..split];
    let body = trimmed[split..].trim();
    if body.is_empty() {
        return None;
    }
    let unordered = matches!(marker, "•" | "◦" | "▪" | "‣" | "–" | "—" | "-")
        || marker.chars().count() == 1 && matches!(marker.chars().next(), Some('·' | '*'));
    if unordered {
        return Some(ListItem {
            kind: ListKind::Unordered,
            marker: marker.into(),
            body: body.into(),
        });
    }
    let ordered = marker
        .trim_end_matches(['.', ')'])
        .chars()
        .all(|c| c.is_ascii_digit() || c.is_ascii_alphabetic())
        && marker.ends_with(['.', ')']);
    ordered.then(|| ListItem {
        kind: ListKind::Ordered,
        marker: marker.into(),
        body: body.into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_bullets_and_ordered_markers() {
        assert_eq!(
            parse_list_item("• first").unwrap().kind,
            ListKind::Unordered
        );
        assert_eq!(
            parse_list_item("2. second").unwrap().kind,
            ListKind::Ordered
        );
        assert!(parse_list_item("ordinary text - not a list").is_none());
    }
}
