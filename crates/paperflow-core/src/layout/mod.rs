mod blocks;
mod columns;
pub(crate) mod headings;
mod lines;

pub(crate) use columns::build_page_blocks;
pub(crate) use headings::infer_headings;
pub(crate) use lines::group_spans_into_lines;
