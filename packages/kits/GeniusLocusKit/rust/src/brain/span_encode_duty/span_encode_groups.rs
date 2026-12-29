use std::ops::Range;

pub(crate) fn span_encode_groups(ranges: &[Range<usize>], max_spans: usize) -> Vec<Range<usize>> {
    let mut groups: Vec<Range<usize>> = Vec::new();
    let mut spans = 0usize;
    for (index, range) in ranges.iter().enumerate() {
        match groups.last_mut() {
            Some(group) if spans + range.len() <= max_spans => {
                group.end = index + 1;
                spans += range.len();
            }
            _ => {
                groups.push(index..index + 1);
                spans = range.len();
            }
        }
    }
    groups
}
