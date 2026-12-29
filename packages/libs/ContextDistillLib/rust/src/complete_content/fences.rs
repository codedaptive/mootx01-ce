//! Code-fence tracking shared by the transforms.

use crate::python_text::is_python_whitespace;
use super::lines::trim;

// mode 0: arbitrary whitespace, 1: up to three whitespace characters,
// mode 2: up to three literal spaces.
fn fence_marker(line: &str, mode: u8) -> Option<(char, usize, usize)> {
    let mut at = 0;
    let mut n = 0;
    for c in line.chars() {
        if !(if mode == 2 { c == ' ' } else { is_python_whitespace(c) }) {
            break;
        }
        if mode != 0 && n == 3 {
            break;
        }
        n += 1;
        at += c.len_utf8();
    }
    let c = line[at..].chars().next()?;
    if c != '`' && c != '~' {
        return None;
    }
    let len = line[at..].chars().take_while(|v| *v == c).count();
    (len >= 3).then_some((c, len, at + len))
}

pub(super) fn fence_step(line: &str, mode: u8, fence: &mut Option<(char, usize)>) -> bool {
    if let Some((c, n, end)) = fence_marker(line, mode) {
        match *fence {
            None => *fence = Some((c, n)),
            Some((old, len)) if old == c && n >= len && trim(&line[end..]).is_empty() => {
                *fence = None
            }
            _ => {}
        }
        true
    } else {
        false
    }
}
