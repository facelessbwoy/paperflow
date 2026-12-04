mod blocks;
mod columns;
pub(crate) mod headings;
mod lines;

#[cfg(test)]
pub(crate) use columns::build_page_blocks;
pub(crate) use columns::build_page_blocks_from_spans;
pub(crate) use lines::group_spans_into_lines;
