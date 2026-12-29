// MARK: - Timestamp normalization

/// Normalize a MemPalace timestamp to LocusKit's canonical ISO8601 form
/// (`YYYY-MM-DDTHH:MM:SS.fffZ`), or `None` when the string is not a
/// recognizable UTC instant (the verbatim value stays in frontmatter
/// regardless, so `None` loses nothing).
///
/// MemPalace writes four shapes, all UTC:
///   - `"2026-05-08T04:27:12.542283"` — naive microseconds (`filed_at`)
///   - `"2026-05-29T08:38:47.205501+00:00"` — explicit UTC offset
///     (tunnel `created_at`)
///   - `"2026-04-28 02:48:07"` — SQLite `CURRENT_TIMESTAMP` (KG rows)
///   - `"2026-05-08"` — date-only (diary `date`)
///
/// This is a PURE STRING transform (truncate/pad the fraction to
/// milliseconds, naive == UTC, `T00:00:00.000Z` for date-only) — no date
/// library — so the output is trivially byte-identical across ports. A
/// non-UTC offset returns `None` rather than doing timezone arithmetic
/// two runtimes might disagree on.
pub fn canonical_iso8601_from_mem_palace(raw: &str) -> Option<String> {
    let mut chars: Vec<u8> = raw.as_bytes().to_vec();

    fn is_digit(c: u8) -> bool {
        c.is_ascii_digit()
    }

    // Date-only: "YYYY-MM-DD".
    if chars.len() == 10 {
        if chars[4] != b'-' || chars[7] != b'-' {
            return None;
        }
        if ![0usize, 1, 2, 3, 5, 6, 8, 9].iter().all(|&i| is_digit(chars[i])) {
            return None;
        }
        return Some(format!("{}T00:00:00.000Z", raw));
    }

    if chars.len() < 19 {
        return None;
    }

    // SQLite CURRENT_TIMESTAMP separator: " " → "T".
    if chars[10] == b' ' {
        chars[10] = b'T';
    }

    // Strip a UTC suffix; reject any other offset (no tz arithmetic).
    if chars.last() == Some(&b'Z') {
        chars.pop();
    } else if chars.len() >= 25 && &chars[chars.len() - 6..] == b"+00:00" {
        chars.truncate(chars.len() - 6);
    } else if chars.len() > 19 && chars[19..].iter().any(|&c| c == b'+' || c == b'-') {
        return None;
    }

    // Validate the 19-char date-time prefix.
    if chars.len() < 19
        || chars[4] != b'-'
        || chars[7] != b'-'
        || chars[10] != b'T'
        || chars[13] != b':'
        || chars[16] != b':'
        || ![0usize, 1, 2, 3, 5, 6, 8, 9, 11, 12, 14, 15, 17, 18]
            .iter()
            .all(|&i| is_digit(chars[i]))
    {
        return None;
    }

    // Fraction: absent → ".000"; present → digits truncated/padded to
    // milliseconds (canonical `.withFractionalSeconds` is 3 digits).
    let mut fraction = "000".to_owned();
    if chars.len() > 19 {
        if chars[19] != b'.' {
            return None;
        }
        let digits = &chars[20..];
        if digits.is_empty() || !digits.iter().all(|&c| is_digit(c)) {
            return None;
        }
        let mut padded: Vec<u8> = digits.to_vec();
        padded.extend_from_slice(b"000");
        fraction = String::from_utf8_lossy(&padded[..3]).into_owned();
    }
    // The prefix is validated ASCII; from_utf8 cannot fail here.
    let prefix = std::str::from_utf8(&chars[..19]).ok()?;
    Some(format!("{prefix}.{fraction}Z"))
}
