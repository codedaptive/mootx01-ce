use std::path::Path;
use std::path::PathBuf;

use super::link_limit::LINK_LIMIT;
use super::normalize;
use super::resolve_existing_prefix::resolve_existing_prefix;

pub(super) fn resolve_through_links(path: &Path, hops: usize) -> PathBuf {
    let Some((mut resolved, tail)) = resolve_existing_prefix(path) else {
        return normalize(path);
    };
    for (i, name) in tail.iter().enumerate() {
        match name.to_str() {
            Some("..") => {
                resolved.pop();
            }
            Some(".") => {}
            _ => {
                let candidate = resolved.join(name);
                if let Some(target) = (hops < LINK_LIMIT).then(|| std::fs::read_link(&candidate).ok()).flatten() {
                    let mut next = resolved.join(target);
                    next.extend(&tail[i + 1..]);
                    return resolve_through_links(&next, hops + 1);
                }
                resolved = candidate;
            }
        }
    }
    resolved
}
