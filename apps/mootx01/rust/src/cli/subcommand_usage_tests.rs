// codechi:test zut
//! Unit tests for `subcommand_usage`.

use crate::cli::subcommand_usage;

/// Help text for `upgrade` must document `--backfill-only` so operators
/// and scripts can discover the flag.
#[test]
fn upgrade_help_mentions_backfill_only() {
    let help = subcommand_usage("upgrade");
    assert!(
        help.contains("--backfill-only"),
        "upgrade help must document --backfill-only; got: {help}"
    );
}
