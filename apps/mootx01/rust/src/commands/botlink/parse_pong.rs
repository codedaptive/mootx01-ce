use super::PongFields;

/// Parse the `moot_estate_ping` pong payload into attribution fields.
///
/// Operates on the HEAD LINE ONLY. Lines after the first, trimmed and
/// non-empty, are advisories — the caller prints them to stderr; they never
/// appear in the stdout JSON.
///
/// Head must start with "pong: estate" or all fields are None.
/// Fields are optional by parse: absent when not extractable, never invented.
pub(super) fn parse_pong(text: &str) -> PongFields {
    let mut lines = text.split('\n');
    let head = lines.next().unwrap_or("").to_string();
    // Advisories: lines after the first, trimmed, non-empty.
    let advisories: Vec<String> = lines
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect();

    if !head.starts_with("pong: estate") {
        return PongFields { estate: None, estate_id: None, build: None, advisories };
    }

    // Both estate and estate_id are extracted ONLY when a '[' … ']' bracket
    // pair is present (open < close); the whole name/id block sits inside that
    // one guard, so a head without brackets yields both as None. Without the
    // guard, a head like "pong: estate Foo is live — build 2.0" would emit the
    // garbage string " Foo is live — build 2.0" as the estate name.
    let (estate, estate_id) = if let (Some(open), Some(close)) = (head.find('['), head.find(']')) {
        if open < close {
            let id = &head[open + 1..close];
            let estate_id = if !id.is_empty() { Some(id.to_string()) } else { None };
            // Estate name sits between "pong: estate" and '[', trimmed.
            let name_start = "pong: estate".len();
            let name = head[name_start..open].trim();
            let estate = if !name.is_empty() { Some(name.to_string()) } else { None };
            (estate, estate_id)
        } else {
            (None, None)
        }
    } else {
        (None, None)
    };

    // Build: text after "build " to end of head.
    let build = head.find("build ").map(|pos| {
        head[pos + "build ".len()..].trim().to_string()
    }).filter(|b| !b.is_empty());

    PongFields { estate, estate_id, build, advisories }
}
