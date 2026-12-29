use super::*;

/// Page size requested from `moot_memory_list` (server maximum).
const ESTATE_LIST_PAGE_SIZE: u64 = 200;

/// How many times a stale or expired cursor restarts the enumeration before
/// the refusal is returned to the caller.
const ESTATE_LIST_MAX_RESTARTS: usize = 3;

/// List estate records whose location begins with `location_prefix` via
/// `moot_memory_list`, then complete them with `estate_get_batch`.
///
/// Only active rows exist on the wire: the server omits superseded rows from
/// `moot_memory_list`. The listing is complete across pages: each call asks for
/// `limit` 200 and the loop re-sends with `cursor = next_cursor` while
/// `has_more` is true. A refusal with code `cursor_stale` or `cursor_expired`
/// discards the ids collected so far and restarts without a cursor, at most
/// `ESTATE_LIST_MAX_RESTARTS` times; any other refusal is returned. A page
/// whose `data` lacks `memories` or `has_more` is `Transport("malformed page")`,
/// never an empty page. A `next_cursor` already seen at any earlier page — not
/// only the immediately previous one — is the same `Transport("malformed
/// page")` error: a server alternating between cursors (c1, c2, c1, …) cannot
/// spin this client forever. Errors from `estate_get_batch` are returned as-is.
///
/// ARIA v2: file memories are stored in the "Agentic Memory" wing regardless
/// of their location prefix; `room` equals the full location string. Strip
/// leading slashes before matching so both "/" and "" return empty rather than
/// sending wing="" (server rejects minLength:1). For an exact file location
/// (3+ components, no trailing slash) supply the full prefix as `room`; for a
/// directory prefix (trailing slash) omit `room` and filter client-side.
pub(super) fn estate_list(daemon: &dyn DaemonHttp, port: u16, location_prefix: &str) -> Result<Vec<EstateRecord>, DaemonCallError> {
    // Normalize: strip leading slashes so both ports agree on every input shape.
    let prefix = location_prefix.trim_start_matches('/');
    if prefix.is_empty() {
        return Ok(Vec::new());
    }
    let ends_with_slash = location_prefix.ends_with('/');
    let component_count = prefix.split('/').count();
    // Supply `room` only for exact file lookups (3+ segments, no trailing slash).
    let base_args = if !ends_with_slash && component_count >= 3 {
        json!({ "wing": "Agentic Memory", "room": prefix, "limit": ESTATE_LIST_PAGE_SIZE })
    } else {
        json!({ "wing": "Agentic Memory", "limit": ESTATE_LIST_PAGE_SIZE })
    };
    let malformed = || DaemonCallError::Transport("malformed page".to_string());

    // Walk every page, collecting ids. Each row carries only memory_id/fetch/
    // subject/provenance; estate_get_batch supplies location, content, state.
    let mut ids: Vec<String> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut cursor: Option<String> = None;
    // Every cursor this call has walked, not just the immediately previous
    // one. A server alternating between cursors (c1, c2, c1, c2, …) would
    // pass a single-value comparison against `cursor` forever; tracking the
    // whole set catches the repeat on its second appearance.
    let mut seen_cursors = std::collections::HashSet::new();
    let mut restarts = 0usize;
    loop {
        let mut args = base_args.clone();
        if let Some(c) = &cursor {
            args["cursor"] = json!(c);
        }
        let resp = match call_tool(daemon, port, "moot_memory_list", args) {
            Ok(resp) => resp,
            Err(DaemonCallError::Refused { code, message })
                if code == "cursor_stale" || code == "cursor_expired" =>
            {
                // The inventory moved under the cursor: start over from the
                // first page so the listing stays complete.
                if restarts >= ESTATE_LIST_MAX_RESTARTS {
                    return Err(DaemonCallError::Refused { code, message });
                }
                restarts += 1;
                ids.clear();
                seen.clear();
                cursor = None;
                seen_cursors.clear();
                continue;
            }
            Err(e) => return Err(e),
        };
        // v2 envelope: result.structuredContent.data.{memories, has_more, next_cursor}
        let data = resp.pointer("/result/structuredContent/data").ok_or_else(malformed)?;
        let arr = data["memories"].as_array().ok_or_else(malformed)?;
        let has_more = data["has_more"].as_bool().ok_or_else(malformed)?;
        for item in arr {
            if let Some(memory_id) = item["memory_id"].as_str() {
                // The server never repeats an id across pages; the set guards the
                // batch call, which rejects duplicate memory_ids.
                if seen.insert(memory_id.to_string()) {
                    ids.push(memory_id.to_string());
                }
            }
        }
        if !has_more {
            break;
        }
        // has_more without a fresh cursor cannot be walked; report it rather
        // than return the pages read so far as the whole wing. A cursor already
        // seen — at any earlier page, not just the immediately previous one —
        // fails the same way: a server alternating cursors cannot spin this
        // client forever.
        let next = data["next_cursor"].as_str().map(str::to_string);
        match next {
            Some(next) if seen_cursors.insert(next.clone()) => {
                cursor = Some(next);
            }
            _ => return Err(malformed()),
        }
    }

    // Client-side prefix filter for directory queries where room was omitted.
    Ok(estate_get_batch(daemon, port, &ids)?
        .into_iter()
        .filter(|record| record.location.starts_with(prefix))
        .collect())
}
