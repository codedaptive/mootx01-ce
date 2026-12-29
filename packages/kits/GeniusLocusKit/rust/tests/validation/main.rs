// The validation group: tests whose result is a measurement compared with a
// threshold (rule 11). Selected only by GROUP=validation. Every file in this
// directory is a module of this program; autotests is off in the manifest, so
// a file not listed here does not run.
//
// `scratch` (tests/scratch.rs) and `finisher_estate`
// (tests/integration/finisher_estate.rs) are shared with the other programs
// and included by path.
#[path = "../scratch.rs"]
mod scratch;
#[path = "../integration/finisher_estate.rs"]
mod finisher_estate;

mod duty_count_yields_to_search_tests;
mod finisher_wal_peak_tests;
