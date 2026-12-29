//! The first check `OwnerOnlyTarget::open` makes, on both its paths (the
//! normal open and a denied one): whether the entry is reached through a
//! link. Plain comparison, so it is unit-tested on every platform; only
//! Windows builds use it.

/// `FILE_ATTRIBUTE_REPARSE_POINT`: a link, junction or placeholder.
const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0000_0400;
const BACKSLASH: u16 = 0x5C;

/// Whether the entry is redirected: its `attributes` mark a reparse point, or
/// the path its handle reports (`final_path`) is not the path named
/// (`named_path`), which also catches a junction in a middle component. The
/// paths are UTF-16 with no trailing NUL.
pub(crate) fn redirected(attributes: u32, named_path: &[u16], final_path: &[u16]) -> bool {
    attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0 || !same_path(named_path, final_path)
}

/// Whether two paths name the same entry: equal after ASCII case folding,
/// with one trailing backslash ignored unless it ends a drive root. Only
/// ASCII folds, so a non-ASCII case difference counts as different, which
/// refuses rather than restricts the wrong entry.
fn same_path(a: &[u16], b: &[u16]) -> bool {
    let (a, b) = (trim_trailing_backslash(a), trim_trailing_backslash(b));
    a.len() == b.len() && a.iter().zip(b).all(|(&x, &y)| fold_ascii(x) == fold_ascii(y))
}

/// `path` without one trailing backslash, unless the path is a drive root
/// (`\\?\X:\`), whose backslash is part of its name.
fn trim_trailing_backslash(path: &[u16]) -> &[u16] {
    match path {
        [rest @ .., BACKSLASH] if !is_drive_root(path) => rest,
        _ => path,
    }
}

/// Whether `path` is exactly `\\?\X:\`.
fn is_drive_root(path: &[u16]) -> bool {
    matches!(path, [BACKSLASH, BACKSLASH, 0x3F, BACKSLASH, _, 0x3A, BACKSLASH])
}

/// `unit` lowercased if it is an ASCII capital letter.
fn fold_ascii(unit: u16) -> u16 {
    match unit {
        0x41..=0x5A => unit + 0x20,
        _ => unit,
    }
}
