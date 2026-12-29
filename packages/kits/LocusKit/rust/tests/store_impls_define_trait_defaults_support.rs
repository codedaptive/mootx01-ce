// The DrawerStore source scanner shared by the unit program (tests/main.rs, the
// fixed-text cases in store_impls_define_trait_defaults.rs) and the integration
// program (tests/integration/main.rs through #[path], the real-tree cases in
// integration/store_impls_define_trait_defaults.rs). Each program uses part of it,
// hence the allow. One file past 150 lines because the scanner is one piece both
// programs share.
#![allow(dead_code)]
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

pub(crate) const EXEMPT: [&str; 5] = [
    "metadata",
    "has_association_between_drawers",
    "all_active_tunnels",
    "taxonomy",
    "atomic_file_conflict_proposal",
];

// Only identifiers and punctuation matter; literals and comments are opaque.
pub(crate) fn tokens(source: &str) -> Vec<String> {
    let bytes = source.as_bytes();
    let mut result = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i].is_ascii_whitespace() {
            i += 1;
        } else if bytes[i..].starts_with(b"//") {
            i += 2;
            while i < bytes.len() && bytes[i] != b'\n' { i += 1; }
        } else if bytes[i..].starts_with(b"/*") {
            i += 2;
            let mut depth = 1;
            while depth > 0 && i < bytes.len() {
                if bytes[i..].starts_with(b"/*") { depth += 1; i += 2; }
                else if bytes[i..].starts_with(b"*/") { depth -= 1; i += 2; }
                else { i += 1; }
            }
            assert_eq!(depth, 0, "unterminated block comment");
        } else if let Some(end) = literal_end(source, i) {
            i = end;
        } else if bytes[i].is_ascii_alphabetic() || bytes[i] == b'_' {
            let start = i;
            i += 1;
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') { i += 1; }
            result.push(source[start..i].to_owned());
        } else {
            if bytes[i].is_ascii() { result.push(char::from(bytes[i]).to_string()); }
            i += 1;
        }
    }
    result
}

// The end of the string or char literal at `start`, raw or not, with any `b`, `br`,
// `c` or `cr` prefix. The prefix is checked first so `b"}"` is never read as the
// identifier `b` followed by a string; `r#name` (a raw identifier) is no literal.
fn literal_end(source: &str, start: usize) -> Option<usize> {
    let bytes = source.as_bytes();
    let body = match &bytes[start..] {
        [b'b' | b'c', b'r' | b'"', ..] | [b'b', b'\'', ..] => start + 1,
        _ => start,
    };
    match bytes[body] {
        b'r' => raw_string_end(bytes, body),
        b'"' => Some(quoted_end(bytes, body, b'"')),
        b'\'' => char_end(source, body),
        _ => None,
    }
}

fn quoted_end(bytes: &[u8], start: usize, quote: u8) -> usize {
    let mut i = start + 1;
    while i < bytes.len() {
        if bytes[i] == b'\\' { i += 2; }
        else if bytes[i] == quote { return i + 1; }
        else { i += 1; }
    }
    panic!("unterminated literal");
}

fn char_end(source: &str, start: usize) -> Option<usize> {
    let rest = source.get(start + 1..)?;
    let first = rest.chars().next()?;
    if first == '\\' {
        let end = quoted_end(source.as_bytes(), start, b'\'');
        return Some(end);
    }
    let end = start + 1 + first.len_utf8();
    (source.as_bytes().get(end) == Some(&b'\'')).then_some(end + 1)
}

fn raw_string_end(bytes: &[u8], start: usize) -> Option<usize> {
    let mut i = start + 1;
    while bytes.get(i) == Some(&b'#') { i += 1; }
    if bytes.get(i) != Some(&b'"') { return None; }
    let hashes = i - start - 1;
    i += 1;
    while i < bytes.len() {
        if bytes[i] == b'"' && bytes.get(i + 1..i + 1 + hashes) == Some(&bytes[start + 1..start + 1 + hashes]) {
            return Some(i + 1 + hashes);
        }
        i += 1;
    }
    panic!("unterminated raw string");
}

fn closing_brace(tokens: &[String], open: usize) -> usize {
    let mut depth = 0;
    for (i, token) in tokens.iter().enumerate().skip(open) {
        match token.as_str() {
            "{" => depth += 1,
            "}" => { depth -= 1; if depth == 0 { return i; } }
            _ => {}
        }
    }
    panic!("unclosed block");
}

// One item of a token range: whether a cfg attribute among its outer attributes
// gates it to tests, the index of its keyword (`fn`, `impl`, `mod`, ...) after the
// attributes, visibility and qualifiers, and the `{` opening its body if it has one.
struct Item {
    test_only: bool,
    keyword: usize,
    body: Option<usize>,
}

// The items in `ts[start..end]`, the range being a file or a block's inside. An
// inner attribute at its start that gates it to tests gives no items at all.
fn items(ts: &[String], start: usize, end: usize) -> Vec<Item> {
    let mut i = start;
    while i < end && ts[i] == "#" && ts[i + 1] == "!" {
        let close = attribute_end(ts, i);
        if test_attribute(&ts[i + 2..close]) { return Vec::new(); }
        i = close;
    }
    let mut result = Vec::new();
    while i < end {
        let mut test_only = false;
        while i < end && ts[i] == "#" {
            let close = attribute_end(ts, i);
            test_only |= test_attribute(&ts[i + 1..close]);
            i = close;
        }
        let keyword = keyword_at(ts, i);
        let (body, next) = item_end(ts, keyword, end);
        result.push(Item { test_only, keyword, body });
        i = next;
    }
    result
}

// The index just past the `]` that closes the attribute starting with `#` at `at`.
fn attribute_end(ts: &[String], at: usize) -> usize {
    let mut depth = 0;
    for (i, token) in ts.iter().enumerate().skip(at) {
        match token.as_str() {
            "[" => depth += 1,
            "]" => { depth -= 1; if depth == 0 { return i + 1; } }
            _ => {}
        }
    }
    panic!("unclosed attribute");
}

// Whether `[ .. ]` is a cfg whose predicate counts as test-gated (`test_predicate`).
fn test_attribute(attribute: &[String]) -> bool {
    match attribute {
        [_, name, open, predicate @ .., close, _] => name == "cfg" && open == "(" && close == ")" && test_predicate(predicate),
        _ => false,
    }
}

// `test`, or `any(..)` / `all(..)` with a test-gated argument (an `any` that a feature
// can also satisfy counts: such an item is a test seam); `not(..)` never is, since
// `not(test)` is the product side.
fn test_predicate(predicate: &[String]) -> bool {
    match predicate {
        [only] => only == "test",
        [op, open, args @ .., close] if (op == "any" || op == "all") && open == "(" && close == ")" => {
            let mut depth = 0;
            args.split(|token| {
                match token.as_str() {
                    "(" => depth += 1,
                    ")" => depth -= 1,
                    _ => {}
                }
                token == "," && depth == 0
            })
            .any(test_predicate)
        }
        _ => false,
    }
}

// Skip visibility (`pub`, `pub(crate)`) and qualifiers to the item's keyword.
fn keyword_at(ts: &[String], mut i: usize) -> usize {
    loop {
        match ts[i].as_str() {
            "pub" if ts[i + 1] == "(" => i = (i + 1..ts.len()).find(|&j| ts[j] == ")").expect("unclosed visibility") + 1,
            "pub" | "unsafe" | "async" | "const" | "extern" | "default" => i += 1,
            _ => return i,
        }
    }
}

// An item ends at its first `;` outside (), [] and {}, or at the `}` closing its
// first `{` outside () and []; so `[u8; 4]` in an impl header does not end it.
// Returns the body's `{`, if any, and the index after the item.
fn item_end(ts: &[String], keyword: usize, end: usize) -> (Option<usize>, usize) {
    let mut depth = 0;
    for i in keyword..end {
        match ts[i].as_str() {
            "(" | "[" => depth += 1,
            ")" | "]" => depth -= 1,
            ";" if depth == 0 => return (None, i + 1),
            "{" if depth == 0 => return (Some(i), closing_brace(ts, i) + 1),
            _ => {}
        }
    }
    (None, end)
}

// The fns at depth one of the block opening at `open`, each with the `{` of its
// body when it has one. Fns gated to tests are not part of the product block.
pub(crate) fn methods(ts: &[String], open: usize) -> Vec<(String, Option<usize>)> {
    items(ts, open + 1, closing_brace(ts, open))
        .into_iter()
        .filter(|item| !item.test_only && ts[item.keyword] == "fn")
        .map(|item| (ts[item.keyword + 1].clone(), item.body))
        .collect()
}

fn trait_methods(ts: &[String]) -> Vec<(String, Option<usize>)> {
    let trait_at = ts.windows(2).position(|w| w[0] == "trait" && w[1] == "DrawerStore").expect("DrawerStore trait not found");
    let open = (trait_at + 2..ts.len()).find(|&i| ts[i] == "{").expect("trait body not found");
    methods(ts, open)
}

pub(crate) fn default_methods(source: &str) -> BTreeSet<String> {
    trait_methods(&tokens(source)).into_iter().filter_map(|(name, body)| body.map(|_| name)).collect()
}

// Each default method's body tokens, between its braces.
pub(crate) fn default_bodies(source: &str) -> BTreeMap<String, Vec<String>> {
    let ts = tokens(source);
    trait_methods(&ts)
        .into_iter()
        .filter_map(|(name, body)| body.map(|open| (name, ts[open + 1..closing_brace(&ts, open)].to_vec())))
        .collect()
}

// The X of every `self . X (` in `body`.
pub(crate) fn self_calls(body: &[String]) -> BTreeSet<String> {
    body.windows(4).filter(|w| w[0] == "self" && w[1] == "." && w[3] == "(").map(|w| w[2].clone()).collect()
}

// How many defaulted and required methods `DrawerStore` declares today. A change to
// the trait changes these: update them after checking the new method against EXEMPT.
const TRAIT_DEFAULTS: usize = 160;
const TRAIT_REQUIRED: usize = 4;

// Known facts of the real trait the scan must reproduce: eight named methods in
// their kind, then the exact counts, so a scanner that loses a method, or misreads
// one into the other kind, fails here; a misread name is caught only if it is one
// of the eight named methods.
pub(crate) fn trait_anchors_hold(source: &str) -> Result<(), String> {
    let declared = trait_methods(&tokens(source));
    let with_body = |has_body: bool| {
        declared.iter().filter(|(_, body)| body.is_some() == has_body).map(|(name, _)| name.as_str()).collect::<BTreeSet<_>>()
    };
    let defaults = with_body(true);
    if defaults.len() < 150 { return Err(format!("only {} default methods parsed", defaults.len())); }
    let not_default = ["set_source_mutation_observer", "add_tunnel_audited", "unretire_tunnel_audited", "get_container_fingerprint"]
        .into_iter()
        .find(|name| !defaults.contains(name));
    if let Some(name) = not_default { return Err(format!("{name} is not a trait default")); }
    let required = with_body(false);
    if let Some(name) = ["read_manifest", "set_meta", "all_drawers", "room_level_fingerprints"].into_iter().find(|name| !required.contains(name)) {
        return Err(format!("{name} is not declared without a body"));
    }
    if (defaults.len(), required.len()) != (TRAIT_DEFAULTS, TRAIT_REQUIRED) {
        return Err(format!(
            "parsed {} defaults and {} required methods; the trait has {TRAIT_DEFAULTS} and {TRAIT_REQUIRED}",
            defaults.len(),
            required.len()
        ));
    }
    Ok(())
}

pub(crate) fn product_impls(source: &str) -> Vec<(String, BTreeSet<String>)> {
    let ts = tokens(source);
    let mut result = Vec::new();
    collect_impls(&ts, 0, ts.len(), &mut result);
    result
}

// Push each `impl .. DrawerStore for T` in `ts[start..end]` that is not gated to
// tests, entering inline modules that are not gated either.
fn collect_impls(ts: &[String], start: usize, end: usize, result: &mut Vec<(String, BTreeSet<String>)>) {
    for item in items(ts, start, end) {
        let (false, Some(open)) = (item.test_only, item.body) else { continue };
        match ts[item.keyword].as_str() {
            "mod" => collect_impls(ts, open + 1, closing_brace(ts, open), result),
            "impl" => {
                let header = &ts[item.keyword + 1..open];
                if let Some(trait_at) = header.windows(2).position(|w| w[0] == "DrawerStore" && w[1] == "for") {
                    let name = header[trait_at + 2..].join("").replace("dynDrawerStore", "dyn DrawerStore");
                    result.push((name, methods(ts, open).into_iter().map(|(name, _)| name).collect()));
                }
            }
            _ => {}
        }
    }
}

// The `mod X;` declarations at the top of a file whose attributes gate them to tests.
pub(crate) fn test_only_modules(source: &str) -> BTreeSet<String> {
    let ts = tokens(source);
    items(&ts, 0, ts.len())
        .into_iter()
        .filter(|item| item.test_only && item.body.is_none() && ts[item.keyword] == "mod")
        .map(|item| ts[item.keyword + 1].clone())
        .collect()
}

// Where the out-of-line modules a file declares live: beside lib.rs or mod.rs,
// and in `foo/` for `foo.rs`.
pub(crate) fn module_dir(file: &Path) -> PathBuf {
    if file.file_name().is_some_and(|name| name == "lib.rs" || name == "mod.rs") {
        file.parent().expect("module file has a parent").to_path_buf()
    } else {
        file.with_extension("")
    }
}

// The .rs files under `dir`. The root call then drops, for every file found, the
// test-only modules it declares: `<module_dir>/X.rs` and everything in `<module_dir>/X/`.
pub(crate) fn rust_files(dir: &Path, root: bool, files: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() { rust_files(&path, false, files); }
        else if path.extension().is_some_and(|s| s == "rs") { files.push(path); }
    }
    if !root { return; }
    let test_only: Vec<PathBuf> = files
        .iter()
        .flat_map(|file| {
            let dir = module_dir(file);
            test_only_modules(&fs::read_to_string(file).unwrap())
                .into_iter()
                .flat_map(move |name| [dir.join(format!("{name}.rs")), dir.join(name)])
        })
        .collect();
    files.retain(|file| !test_only.iter().any(|module| file.starts_with(module)));
}
