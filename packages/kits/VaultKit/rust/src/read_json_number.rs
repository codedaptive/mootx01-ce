//! `read_json_number`: one JSON number literal, kept as its source text.

/// Reads the number literal that starts at byte `*pos` of `text`, as RFC 8259
/// spells it (`-`? int frac? exp?, no leading zero, digits after `.` and after
/// the exponent), and moves `*pos` past it. The text is returned unconverted,
/// so no number is out of range. `None` when no well-formed literal starts
/// there.
pub(crate) fn read_json_number(text: &str, pos: &mut usize) -> Option<String> {
    let bytes = text.as_bytes();
    let next_in = |at: usize, set: &[u8]| bytes.get(at).is_some_and(|byte| set.contains(byte));
    let mut end = *pos + usize::from(next_in(*pos, b"-"));
    end = if next_in(end, b"0") { end + 1 } else { digits(bytes, end)? };
    if next_in(end, b".") {
        end = digits(bytes, end + 1)?;
    }
    if next_in(end, b"eE") {
        end += 1;
        end = digits(bytes, end + usize::from(next_in(end, b"+-")))?;
    }
    let number = text.get(*pos..end)?.to_owned();
    *pos = end;
    Some(number)
}

/// The end of the run of ASCII digits at `start`; `None` when there is none.
fn digits(bytes: &[u8], start: usize) -> Option<usize> {
    let end = start + bytes.get(start..)?.iter().take_while(|byte| byte.is_ascii_digit()).count();
    (end > start).then_some(end)
}
