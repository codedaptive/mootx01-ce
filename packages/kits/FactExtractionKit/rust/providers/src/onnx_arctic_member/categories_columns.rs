use super::INVALID_MEMBER;
use crate::ArcticMemberOutput;
use std::ops::Range;

pub(super) fn categories_columns(output: Option<&ArcticMemberOutput>, labels: usize) -> Result<Range<usize>, String> {
    let output = output.ok_or(INVALID_MEMBER)?;
    let head = output.heads.iter().find(|head| head.name == "categories").ok_or(INVALID_MEMBER)?;
    let [start, end] = head.columns;
    let fits = usize::try_from(head.width).is_ok_and(|width| width == labels)
        && 0 <= start
        && start <= end
        && end - start == head.width
        && end <= output.width;
    if !fits {
        return Err(INVALID_MEMBER.into());
    }
    let index = |column: i64| usize::try_from(column).map_err(|_| INVALID_MEMBER.to_string());
    Ok(index(start)?..index(end)?)
}

#[cfg(test)]
#[path = "categories_columns_tests.rs"]
mod tests;
