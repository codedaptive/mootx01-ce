//! Native daemon diagnostics: Windows Application Event Log and Linux syslog.
//! The manager compiles this same source; neither app depends on the other.
//! Delivery is best effort. Callers retain stderr for interactive diagnostics.
//! Kept whole, over 150 lines: `apps/moot-mgr/rust/src/main.rs` loads this file by `#[path]`.

/// Native event severity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    /// An operation cannot complete.
    Error,
    /// An operation completed with a degraded capability.
    Warning,
    /// An informational event.
    Information,
}

/// Submit fatal text after removing path-shaped private metadata. Callers keep
/// the complete diagnostic on stderr.
pub fn report_fatal(message: &str) {
    report_event(Level::Error, &redact_private_metadata(message));
}

/// Submit a path-free fatal diagnostic for an estate operation.
pub fn report_estate_fatal(kind: &str, estate_name: Option<&str>) {
    let message = match estate_name {
        Some(name) => format!("mootx01 serve fatal: {kind}; estate '{}'", sanitize_field(name)),
        None => format!("mootx01 serve fatal: {kind}"),
    };
    report_event(Level::Error, &message);
}

/// Submit an event to the platform sink; unsupported platforms do nothing.
pub fn report_event(level: Level, message: &str) {
    platform::report(level, message);
}

fn sanitize_field(field: &str) -> String {
    field.rsplit(['/', '\\']).find(|part| !part.is_empty()).unwrap_or("unknown")
        .chars().map(|ch| if ch.is_control() { '_' } else { ch }).collect()
}

/// Replaces every path-shaped word with `[private-path]` and control characters with
/// `_`, so platform-log copies of a diagnostic carry no private path. A
/// whitespace-separated word is path-shaped when (the rule the Swift twin
/// `ServeMounts.redactPrivateMetadata` applies, pinned by the shared vectors):
/// 1. the word as written holds `/` or `\`;
/// 2. the word with its leading and trailing ASCII punctuation trimmed equals `db.key`
///    in ASCII case, so `db.key.`, `` `db.key` `` and `(db.key)` are caught;
/// 3. the word with only its leading ASCII punctuation trimmed starts with an ASCII
///    letter followed by `:` (a drive prefix), so `(c:` and `"c:"` are caught. The
///    trailing side is not trimmed here because the `:` itself is ASCII punctuation.
/// A redacted word loses its punctuation, a kept word keeps it. `report_fatal` and the
/// serve's skipped-mount warning use it; stderr keeps the unredacted text.
pub(crate) fn redact_private_metadata(message: &str) -> String {
    message.split_whitespace().map(|word| {
        if is_path_shaped(word) {
            "[private-path]".to_string()
        } else {
            sanitize_field(word)
        }
    }).collect::<Vec<_>>().join(" ")
}

/// `redact_private_metadata` for a message whose private paths the caller knows. The
/// word pass splits on whitespace, so a path containing a space leaves the fragments
/// without a separator (`Acme` of `/srv/Client Acme/vault`). Each nonempty known path
/// and its complete quoted Debug rendering are deduplicated and replaced whole by
/// unquoted `[private-path]`, longest first so a database path inside its directory
/// goes as one string. The word pass then runs. Callers also supply actual Path Debug
/// spellings when a lossy Display string cannot represent the path's original bytes.
pub(crate) fn redact_private_metadata_with_paths(message: &str, known_paths: &[String]) -> String {
    let mut paths: Vec<String> = known_paths.iter().filter(|path| !path.is_empty())
        .flat_map(|path| [format!("{path:?}"), path.clone()])
        .collect::<std::collections::BTreeSet<_>>().into_iter().collect();
    paths.sort_by_key(|path| std::cmp::Reverse(path.len()));
    let mut text = message.to_string();
    for path in paths {
        text = text.replace(&path, "[private-path]");
    }
    redact_private_metadata(&text)
}

/// One word's test for `redact_private_metadata`, the three rules listed there: a
/// separator in the word as written, `db.key` with both ends' ASCII punctuation trimmed,
/// or a drive prefix (an ASCII letter then `:`) with only the leading punctuation trimmed.
fn is_path_shaped(word: &str) -> bool {
    let is_punctuation = |ch: char| ch.is_ascii_punctuation();
    let both_trimmed = word.trim_matches(is_punctuation);
    let leading_trimmed = word.trim_start_matches(is_punctuation).as_bytes();
    word.contains('/') || word.contains('\\')
        || both_trimmed.eq_ignore_ascii_case("db.key")
        || (leading_trimmed.get(1) == Some(&b':')
            && leading_trimmed.first().is_some_and(u8::is_ascii_alphabetic))
}

#[cfg(any(target_os = "windows", target_os = "linux", test))]
fn event_text(message: &str) -> String {
    // Native strings terminate at NUL. Preserve its position visibly instead
    // of losing the remainder of a diagnostic supplied by an error value.
    message.replace('\0', "\\0")
}

#[cfg(any(target_os = "windows", test))]
fn event_source() -> String {
    // The Windows source uses the brand's uppercase word and lowercase hex
    // suffix. Derive it from the canonical identity, without adding an Apple
    // logging identity or duplicating the product name at a call site.
    let name = moot_product_identity::storage::UNIX_DATA_FOLDER;
    match name.split_once('x') {
        Some((word, suffix)) => format!("{}x{suffix}", word.to_ascii_uppercase()),
        None => name.to_ascii_uppercase(),
    }
}

#[cfg(any(target_os = "windows", test))]
fn event_chunks(text: &str) -> Vec<Vec<u16>> {
    let mut chunks = Vec::new();
    let mut chunk = Vec::new();
    for ch in text.chars() {
        if chunk.len() + ch.len_utf16() > 30_000 {
            chunk.push(0);
            chunks.push(std::mem::take(&mut chunk));
        }
        chunk.extend(ch.encode_utf16(&mut [0; 2]).iter().copied());
    }
    chunk.push(0);
    chunks.push(chunk);
    chunks
}

#[cfg(target_os = "windows")]
mod platform {
    use super::{event_chunks, event_source, event_text, Level};
    use std::{ptr, sync::Once};
    use windows_sys::Win32::System::{EventLog::*, Registry::*};

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(Some(0)).collect()
    }

    fn register_source(source: &str) {
        static REGISTER: Once = Once::new();
        REGISTER.call_once(|| {
            let key_name = wide(&format!(
                "SYSTEM\\CurrentControlSet\\Services\\EventLog\\Application\\{source}"
            ));
            let types_name = wide("TypesSupported");
            let types =
                u32::from(EVENTLOG_ERROR_TYPE | EVENTLOG_WARNING_TYPE | EVENTLOG_INFORMATION_TYPE);
            let mut key = ptr::null_mut();
            // SAFETY: all UTF-16 buffers are terminated and live for the call;
            // key is an out-parameter, closed only after a successful open.
            unsafe {
                if RegCreateKeyExW(
                    HKEY_LOCAL_MACHINE,
                    key_name.as_ptr(),
                    0,
                    ptr::null(),
                    REG_OPTION_NON_VOLATILE,
                    KEY_SET_VALUE,
                    ptr::null(),
                    &mut key,
                    ptr::null_mut(),
                ) == 0
                {
                    let _ = RegSetValueExW(
                        key,
                        types_name.as_ptr(),
                        0,
                        REG_DWORD,
                        (&types as *const u32).cast(),
                        std::mem::size_of_val(&types) as u32,
                    );
                    let _ = RegCloseKey(key);
                }
            }
            // A per-user process usually cannot create this HKLM key.
            // RegisterEventSourceW explicitly routes unknown sources to the
            // Application log. No elevation or file sink is needed. Without
            // a message resource, Event Viewer Details / event Properties
            // still contain the diagnostic insertion string verbatim.
        });
    }

    pub(super) fn report(level: Level, message: &str) {
        let source = event_source();
        register_source(&source);
        let source = wide(&source);
        let text = event_text(message);
        let kind = match level {
            Level::Error => EVENTLOG_ERROR_TYPE,
            Level::Warning => EVENTLOG_WARNING_TYPE,
            Level::Information => EVENTLOG_INFORMATION_TYPE,
        };
        // SAFETY: source is terminated and retained until registration returns.
        let handle = unsafe { RegisterEventSourceW(ptr::null(), source.as_ptr()) };
        if handle.is_null() {
            return;
        }
        // ReportEventW limits each insertion string to 31,839 UTF-16 units.
        // Split long diagnostics at Unicode scalar boundaries rather than
        // silently dropping the whole event or cutting a surrogate pair.
        for chunk in event_chunks(&text) {
            let pointers = [chunk.as_ptr()];
            // SAFETY: one terminated string, one pointer, no SID or raw data;
            // all buffers and the registered handle remain live for the call.
            unsafe {
                let _ = ReportEventW(
                    handle,
                    kind,
                    0,
                    1,
                    ptr::null_mut(),
                    1,
                    0,
                    pointers.as_ptr(),
                    ptr::null(),
                );
            }
        }
        // SAFETY: handle came from successful RegisterEventSourceW, once closed.
        unsafe {
            let _ = DeregisterEventSource(handle);
        }
    }
}

#[cfg(target_os = "linux")]
mod platform {
    use super::{event_text, Level};
    use std::{ffi::CString, sync::OnceLock};

    pub(super) fn report(level: Level, message: &str) {
        static IDENT: OnceLock<CString> = OnceLock::new();
        IDENT.get_or_init(|| {
            let ident = CString::new(moot_product_identity::storage::UNIX_DATA_FOLDER)
                .expect("product identity contains no NUL");
            // SAFETY: openlog retains the pointer; the CString's allocation
            // lives in IDENT for the process lifetime. No closelog is needed.
            unsafe {
                libc::openlog(ident.as_ptr(), libc::LOG_PID, libc::LOG_USER);
            }
            ident
        });
        let priority = match level {
            Level::Error => libc::LOG_ERR,
            Level::Warning => libc::LOG_WARNING,
            Level::Information => libc::LOG_INFO,
        };
        let text = CString::new(event_text(message)).expect("NULs were escaped");
        // SAFETY: the format is fixed, and text is a terminated C string.
        // A diagnostic containing percent signs is data, never a format string.
        unsafe {
            libc::syslog(
                libc::LOG_USER | priority,
                b"%s\0".as_ptr().cast(),
                text.as_ptr(),
            );
        }
    }
}

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
mod platform {
    use super::Level;

    pub(super) fn report(_level: Level, _message: &str) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn platform_log_long_unicode_text_is_preserved() {
        let text = format!("{}🦀end", "x".repeat(29_999));
        let chunks = event_chunks(&text);
        assert_eq!(chunks.len(), 2);
        let joined: String = chunks
            .iter()
            .map(|c| {
                assert_eq!(c.last(), Some(&0));
                assert!(c.len() <= 30_001);
                String::from_utf16(&c[..c.len() - 1]).unwrap()
            })
            .collect();
        assert_eq!(joined, text);
    }

    #[test]
    fn platform_log_preserves_sink_safe_text() {
        let text = "mootx01 serve fatal: path café 🦀 is 100% unavailable\nsecond line";
        assert_eq!(event_text(text), text);
        assert_eq!(event_text("before\0after"), "before\\0after");
        assert_eq!(event_text(""), "");
        assert_eq!(event_source(), "MOOTx01");
    }

    #[test]
    fn platform_log_redacts_paths_and_sanitizes_estate_fields() {
        let redacted = redact_private_metadata(
            "catalog failed at /Users/alice/Private/estate and C:\\Users\\alice\\db.key",
        );
        assert_eq!(redacted, "catalog failed at [private-path] and [private-path]");
        assert_eq!(sanitize_field("/Users/alice/estate\nname"), "estate_name");
    }

    /// The word-pass vectors the Swift twin pins (`MultiEstateMountSkipReportTests.redactionVectors`,
    /// used by `redactionMatchesTheRustPort`), same inputs and outputs in the same order, so
    /// both ports pin one list: `db.key` in any ASCII case and nothing longer, a drive prefix
    /// (an ASCII letter then `:`) and not a digit or a non-ASCII letter, whitespace runs
    /// collapsed to one space, NUL and DEL in a kept word replaced by `_`, relative and
    /// backslash paths, the empty input, punctuation around `db.key`, a drive prefix behind
    /// leading punctuation (`(c:`, `[d:`), and kept words that keep their punctuation.
    const REDACTION_VECTORS: &[(&str, &str)] = &[
        ("catalog failed at /Users/alice/Private/estate and C:\\Users\\alice\\db.key",
         "catalog failed at [private-path] and [private-path]"),
        ("key DB.Key and db.keys", "key [private-path] and db.keys"),
        ("drive c: and 1: and é:", "drive [private-path] and 1: and é:"),
        ("  a\t\tb\n c  ", "a b c"),
        ("a\u{0}b x\u{7F}", "a_b x_"),
        ("relative/dir and back\\slash", "[private-path] and [private-path]"),
        ("", ""),
        ("x db.key.", "x [private-path]"),
        ("`db.key` (db.key) db.key; \"DB.KEY\":", "[private-path] [private-path] [private-path] [private-path]"),
        ("(c: [d:", "[private-path] [private-path]"),
        ("db.keys. kept. ... (x) [private-path];", "db.keys. kept. ... (x) [private-path];"),
    ];

    /// The public-text vectors the Swift twin pins (`MultiEstateMountSkipReportTests.publicTextVectors`):
    /// (line, the mount's own paths, output). Every occurrence of each known path becomes
    /// `[private-path]`, longest first, then the word pass runs. A path with spaces leaves
    /// no fragment, a file under the directory goes whole in the word pass, an empty path
    /// is ignored, and with no paths the word pass alone runs.
    const PUBLIC_TEXT_VECTORS: &[(&str, &[&str], &str)] = &[
        ("mootx01 serve: mount 'lab' skipped: no estate at /x/Client Acme Merger/lab; remove `--mount lab` from the command.",
         &["/x/Client Acme Merger/lab/estate.sqlite", "/x/Client Acme Merger/lab"],
         "mootx01 serve: mount 'lab' skipped: no estate at [private-path]; remove `--mount lab` from the command."),
        ("cannot open SQLite estate at \"/x/Client Acme Merger/lab/estate.sqlite\": estate-format store",
         &["/x/Client Acme Merger/lab", "/x/Client Acme Merger/lab/estate.sqlite"],
         "cannot open SQLite estate at [private-path]: estate-format store"),
        ("manifest /x/Client Acme Merger/lab/estate.json is not JSON",
         &["/x/Client Acme Merger/lab/estate.sqlite", "/x/Client Acme Merger/lab"],
         "manifest [private-path] is not JSON"),
        ("/p q/r and /p q/r", &["/p q/r"], "[private-path] and [private-path]"),
        ("no estate at /a b/c", &[], "no estate at [private-path] [private-path]"),
        ("a b", &[""], "a b"),
    ];

    #[test]
    fn platform_log_redaction_matches_the_swift_vectors() {
        for (index, (input, output)) in REDACTION_VECTORS.iter().enumerate() {
            assert_eq!(redact_private_metadata(input), *output,
                       "redaction vector {} redact_private_metadata({input:?})", index + 1);
        }
        for (index, (line, paths, output)) in PUBLIC_TEXT_VECTORS.iter().enumerate() {
            let known: Vec<String> = paths.iter().map(|path| path.to_string()).collect();
            assert_eq!(redact_private_metadata_with_paths(line, &known), *output,
                       "public-text vector {} redact_private_metadata_with_paths({line:?}, {paths:?})", index + 1);
        }
    }

    /// Security review F1: punctuation attached to a word does not hide it. `db.key` is
    /// tested with both ends' ASCII punctuation trimmed and a drive prefix with the leading
    /// punctuation trimmed; a matching word becomes `[private-path]`, its punctuation with
    /// it. A kept word keeps its punctuation.
    #[test]
    fn platform_log_redaction_trims_ascii_punctuation_around_a_word() {
        assert_eq!(redact_private_metadata("x db.key."), "x [private-path]");
        assert_eq!(redact_private_metadata("x `db.key`"), "x [private-path]");
        assert_eq!(redact_private_metadata("x (db.key)"), "x [private-path]");
        assert_eq!(redact_private_metadata("x db.key;"), "x [private-path]");
        assert_eq!(redact_private_metadata("x \"DB.KEY\","), "x [private-path]");
        assert_eq!(redact_private_metadata("x (c:x"), "x [private-path]");
        assert_eq!(redact_private_metadata("kept (word); and db.keys."), "kept (word); and db.keys.");
        assert_eq!(redact_private_metadata("x ... ."), "x ... .");
    }

    /// Security review F2: a path with a space splits into words, and only the words that
    /// hold a separator look path-shaped, so `Acme` of `/srv/Client Acme Merger/vault`
    /// would survive the word pass. The paths the caller knows are replaced whole first,
    /// longest first so a database path inside its directory goes as one, then the word
    /// pass runs. An empty known path replaces nothing.
    #[test]
    fn platform_log_known_paths_are_redacted_whole_before_the_word_pass() {
        let directory = "/srv/Client Acme Merger/vault".to_string();
        let database = format!("{directory}/estate.sqlite");
        let both = [directory.clone(), database.clone()];
        assert_eq!(
            redact_private_metadata_with_paths(
                "no estate at /srv/Client Acme Merger/vault; remove `--mount lab` from the command.", &both),
            "no estate at [private-path]; remove `--mount lab` from the command."
        );
        assert_eq!(
            redact_private_metadata_with_paths(
                "/srv/Client Acme Merger/vault/estate.sqlite.pre-encryption holds an estate", &both),
            "[private-path].pre-encryption holds an estate"
        );
        assert_eq!(
            redact_private_metadata_with_paths("at /srv/Client Acme Merger/vault and /srv/Client Acme Merger/vault", &both),
            "at [private-path] and [private-path]"
        );
        assert_eq!(redact_private_metadata_with_paths("a  b /x", &[String::new()]), "a b [private-path]");
        assert_eq!(redact_private_metadata_with_paths("x db.key.", &[]), "x [private-path]");
    }

    /// A diagnostic can print a path with `{:?}`, which escapes quotes, tabs, newlines and
    /// backslashes, so the literal spelling is absent from the message. The known paths
    /// are given literally (a directory, its database, a duplicate and an empty entry);
    /// each one's Debug rendering must also go whole, before the word pass, in the
    /// literal and the rendered diagnostic alike.
    #[test]
    fn platform_log_known_paths_redact_debug_escaped_renderings() {
        let cases = [
            ("/tmp/Client \"X\" Secret Merger/lab", "/tmp/Client \"X\" Secret Merger/lab/estate.sqlite"),
            ("/tmp/Client\tSecret\nMerger/lab", "/tmp/Client\tSecret\nMerger/lab/estate.sqlite"),
            (r"C:\Client Acme Merger\lab", r"C:\Client Acme Merger\lab\estate.sqlite"),
        ];
        for (directory, database) in cases {
            let known = [directory, database, directory, ""].map(str::to_owned);
            for path in [directory, database] {
                let rendered = format!("{:?}", std::path::Path::new(path));
                for message in [format!("no estate at {path}"), format!("no estate at {rendered}")] {
                    let redacted = redact_private_metadata_with_paths(&message, &known);
                    assert_eq!(redacted, "no estate at [private-path]", "redacting {message:?}");
                    for fragment in ["Secret", "Acme", "Client", "Merger", "estate.sqlite"] {
                        assert!(!redacted.contains(fragment), "{fragment:?} leaks: {redacted}");
                    }
                }
            }
        }
    }

    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    #[test]
    fn platform_log_unsupported_target_is_noop() {
        const CHILD: &str = "MOOT_PLATFORM_LOG_NOOP_CHILD";
        if std::env::var_os(CHILD).is_some() {
            report_fatal("mootx01 serve fatal: noop sentinel");
            for level in [Level::Error, Level::Warning, Level::Information] {
                report_event(level, "noop sentinel\0🦀%s");
            }
            return;
        }
        let module = module_path!().split_once("::").unwrap().1;
        let name = format!("{module}::platform_log_unsupported_target_is_noop");
        // A lock cannot isolate fd 1/fd 2: libtest progress output takes no
        // shared lock, and lib tests spawn children inheriting fd 2 (tar in
        // commands/models/tests/ and commands/required_models/tests/). A fresh process isolates those writers.
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", &name, "--nocapture"])
            .env(CHILD, "1")
            .output()
            .unwrap();
        assert!(output.status.success());
        assert!(output.stderr.is_empty(), "no-op must not write stderr");
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            stdout.contains("1 passed"),
            "child test must actually run: {stdout}"
        );
        assert!(
            !stdout.contains("noop sentinel"),
            "no-op must not write stdout"
        );
    }
}
