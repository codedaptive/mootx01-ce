//! The packed-table transform.

use crate::complete_content::fences::fence_step;
use crate::complete_content::gated::gated;
use crate::complete_content::lines::{lines, trim};
use crate::complete_content::counter::Counter;
use super::encode::encode;
use super::ending::ending;
use super::parse::parse;
use super::table_legend::TABLE_LEGEND;
use super::unpack::unpack;

pub(in crate::complete_content) fn tables(source: &str, count: &Counter<'_>) -> String {
    let mut fence = None;
    let mut out = String::new();
    for line in lines(source) {
        if fence_step(line, 0, &mut fence) || fence.is_some() || !trim(line).starts_with(['{', '['])
        {
            out.push_str(line);
            continue;
        }
        let candidate = parse(trim(line)).and_then(|v| {
            let e = encode(&v)?;
            if e == v || unpack(&e)? != v {
                return None;
            }
            Some(format!("{TABLE_LEGEND}{}{}", e.dump(), ending(line)))
        });
        out.push_str(candidate.as_deref().unwrap_or(line));
    }
    gated(source, out, count)
}
