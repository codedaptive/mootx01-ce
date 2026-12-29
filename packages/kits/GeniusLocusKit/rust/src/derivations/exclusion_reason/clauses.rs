// clauses.rs: the clause, range, digest and shape rules of the reason grammar.

use crate::derivations::SourceByteRange;

use super::{uint, ExclusionClause};

pub(super) fn clauses(body: &str, scopes_allowed: bool) -> Option<Vec<ExclusionClause>> {
    body.split(';').map(|clause| {
        let (reference, shapes) = clause.split_once('=')?;
        let (digest, scope) = match reference.split_once('@') {
            Some((digest, ranges)) if scopes_allowed => (digest, Some(ranges.split(',').map(range).collect::<Option<Vec<_>>>()?)),
            Some(_) => return None,
            None => (reference, None),
        };
        if !is_digest(digest) { return None; }
        let shapes: Vec<String> = shapes.split(',').map(|shape| is_shape(shape).then(|| shape.to_owned())).collect::<Option<_>>()?;
        Some(ExclusionClause { digest: digest.to_owned(), scope, shapes })
    }).collect()
}

fn range(text: &str) -> Option<SourceByteRange> {
    let (start, end) = text.split_once(':')?;
    let (start, end) = (uint(start)?, uint(end)?);
    (start < end).then(|| SourceByteRange::new(start, end))
}

pub(super) fn is_digest(text: &str) -> bool {
    text.len() == 64 && text.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn is_shape(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
}
