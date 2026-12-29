use super::REDACTED_PATH;

/// How many Debug-escape layers of each path are matched (see the `fatal_line` module comment).
const ESCAPE_LAYERS: usize = 3;

/// One Debug escape of `s`, as `{:?}` prints it, without the outer quotes.
fn debug_escape(s: &str) -> String {
    let quoted = format!("{s:?}");
    // `{:?}` on a str always prints a leading and a trailing '"'.
    quoted[1..quoted.len() - 1].to_string()
}

/// True for the two path separators matched on every platform.
fn is_separator(c: char) -> bool {
    c == '/' || c == '\\'
}

/// The kept ancestors of `path`: each prefix ending just before a separator that holds a
/// non-separator character and does not end with `:` (see the `fatal_line` module comment).
fn ancestors(path: &str) -> Vec<&str> {
    path.char_indices()
        .filter(|&(_, c)| is_separator(c))
        // Separators are ASCII, so `i` is always a char boundary.
        .map(|(i, _)| &path[..i])
        .filter(|prefix| prefix.chars().any(|c| !is_separator(c)) && !prefix.ends_with(':'))
        .collect()
}

/// True when `form` is made only of `.` and `..` components and separators (see the
/// `fatal_line` module comment). Such a form is never matched.
fn is_dot_only(form: &str) -> bool {
    form.split(is_separator)
        .all(|component| component.is_empty() || component == "." || component == "..")
}

/// The text after the final separator of `form` (all of it when there is none).
fn last_component(form: &str) -> &str {
    match form.rfind(is_separator) {
        Some(i) => &form[i + 1..],
        None => form,
    }
}

/// Replace every occurrence of every known path in `text` with [`REDACTED_PATH`].
///
/// Each path has its trailing `/` and `\` trimmed (a directory named with a trailing
/// separator still matches the path printed inside a longer one), and an empty path is
/// skipped. For the path and each of its kept ancestors the forms matched are: the form
/// itself, its Debug escape applied one, two and three times, and its last component in
/// curly quotes (skipped when empty, ending with `:`, or "." or ".."). A path or ancestor
/// made only of `.` and `..` components contributes no form. The `fatal_line` module comment says why each
/// exists. All forms of all paths are deduplicated and replaced longest first (ties in byte
/// order, all comparison on UTF-8 bytes), so a form that is a prefix of a longer one (an
/// ancestor, or a shorter known path) never leaves the longer one's tail in the text.
pub fn redact_known_paths(text: &str, paths: &[String]) -> String {
    let mut variants: Vec<String> = Vec::new();
    for path in paths {
        let trimmed = path.trim_end_matches(['/', '\\']);
        if trimmed.is_empty() {
            continue;
        }
        let mut bases = vec![trimmed];
        bases.extend(ancestors(trimmed));
        for base in bases.into_iter().filter(|base| !is_dot_only(base)) {
            let mut form = base.to_string();
            variants.push(form.clone());
            for _ in 0..ESCAPE_LAYERS {
                form = debug_escape(&form);
                variants.push(form.clone());
            }
            let component = last_component(base);
            if !component.is_empty() && !component.ends_with(':') && !is_dot_only(component) {
                variants.push(format!("\u{201C}{component}\u{201D}"));
            }
        }
    }
    // `len` is the byte length and `cmp` the byte-lexical order of the UTF-8 encoding.
    variants.sort_by(|a, b| b.len().cmp(&a.len()).then_with(|| a.cmp(b)));
    variants.dedup();

    let mut redacted = text.to_string();
    for variant in &variants {
        if redacted.contains(variant.as_str()) {
            redacted = redacted.replace(variant.as_str(), REDACTED_PATH);
        }
    }
    redacted
}
