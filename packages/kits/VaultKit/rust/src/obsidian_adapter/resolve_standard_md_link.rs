//! `resolve_standard_md_link`: the standard-md path of a link, with `relative_md_path` and the private `slug`.

mod relative_md_path;
mod resolve;

pub(super) use relative_md_path::relative_md_path;
pub(super) use resolve::resolve_standard_md_link;
