mod blocks;
mod columns;
pub(crate) mod headings;
mod lines;

pub(crate) use columns::{build_page_blocks, build_page_blocks_from_spans};
pub(crate) use lines::group_spans_into_lines;
