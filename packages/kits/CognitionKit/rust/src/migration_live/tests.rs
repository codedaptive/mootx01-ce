//! Tests of the live migration-benchmark recipe, one file per subject under
//! `migration_live/tests/`. Their shared setup is `migration_live/support.rs`.

mod by_id;
mod by_id_discard_list;
mod by_id_refused_winner;
mod by_name;
mod by_name_terminal_loser;
mod by_name_terminal_winner;
mod confirm_discard;
mod disqualified_marker;
mod live_run;
mod merged_refusal;
mod regression;
mod sqlite;
mod sqlite_reopen;
mod terminal_refusal;
mod terminal_refusal_order;
mod terminal_status_text;
