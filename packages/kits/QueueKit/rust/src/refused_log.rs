// QUEUEKIT_SPEC B-6 (ruling R-68): drain log lines for a refused file's
// retirement or failed move, or a refused claimed row. ENOENT is silent only
// when the source is gone (another drainer retired it). Rust QueueKit logs
// to stderr with a `[QueueKit]` prefix, the std-only convention PersistenceKit
// (`row_store.rs`) and ConvergenceKit (`federation.rs`) use, so the crate takes
// no logging dependency. The text after the prefix is the Swift port's line,
// word for word (`RefusedJobLog`). stderr has no levels, so the Swift error /
// fault split is carried by the text alone: a no-row retire reads
// "the retire matched no row".

mod escaped;
mod refused_file_line;
mod refused_not_retired_line;
mod refused_row_line;
mod write;

/// The test-capture hook: a thread-local list a test binds with `capture`.
/// Every drain runs its decode and retire on the calling thread, so the lines
/// a drain called inside `capture` writes land in that capture and nowhere
/// else; tests on other threads never see them. Compiled only for the crate's
/// own tests, so the product has no hook at all.
#[cfg(test)]
pub(crate) mod tap;

pub(crate) use escaped::escaped;
pub(crate) use refused_file_line::refused_file_line;
pub(crate) use refused_not_retired_line::refused_not_retired_line;
// Its one caller is the PersistenceKit backend, as on the function itself.
#[cfg_attr(not(feature = "persistencekit"), allow(unused_imports))]
pub(crate) use refused_row_line::refused_row_line;
pub(crate) use write::write;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_foreign_name_is_escaped_as_swift_escapes_it() {
        assert_eq!(escaped("0001-s-ab_c.d"), "0001-s-ab_c.d");
        assert_eq!(escaped("a\nretired x"), "a\\u{a}retired\\u{20}x");
        assert_eq!(escaped("é"), "\\u{e9}");
    }

    #[test]
    fn a_not_retired_line_names_the_errno() {
        assert_eq!(
            refused_not_retired_line("0001-s-x", Some(13)),
            "refused job file not retired: move to done/ failed (errno 13) for 0001-s-x"
        );
        assert_eq!(
            refused_not_retired_line("0001-s-x", Some(17)),
            "refused job file not retired: done/ already holds 0001-s-x"
        );
        assert_eq!(
            refused_not_retired_line("a\nretired x", Some(13)),
            "refused job file not retired: move to done/ failed (errno 13) for a\\u{a}retired\\u{20}x"
        );
    }

    #[test]
    fn a_not_retired_line_without_errno_says_no_errno() {
        // Silence requires raw ENOENT and a source gone after another drainer's
        // retirement; NotFound without a raw errno does not qualify.
        let error = std::io::Error::new(std::io::ErrorKind::NotFound, "no raw errno");
        assert_eq!(
            refused_not_retired_line("0001-s-x", error.raw_os_error()),
            "refused job file not retired: move to done/ failed (no errno) for 0001-s-x"
        );
        assert_eq!(
            refused_not_retired_line("a\nretired x", None),
            "refused job file not retired: move to done/ failed (no errno) for a\\u{a}retired\\u{20}x"
        );
    }

    #[test]
    fn write_prefixes_the_line_and_capture_receives_it() {
        let ((), lines) = tap::capture(|| write("x"));
        assert_eq!(lines, vec!["[QueueKit] x".to_string()]);
    }
}
