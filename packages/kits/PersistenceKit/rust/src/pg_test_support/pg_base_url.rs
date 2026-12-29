use super::{required_switch_decision, RequiredSwitchDecision, PG_REQUIRED_ENV, PG_URL_ENV};

/// The base server URL for `test`, decided by `required_switch_decision` on
/// the two environment variables. Panics, naming both variables and `test`,
/// when the URL is unset or empty and `POSTGRES_TEST_REQUIRED` is "1".
/// Otherwise without a URL it prints a skip line naming `test` and both
/// variables and returns `None`; the caller returns without asserting.
pub fn pg_base_url(test: &str) -> Option<String> {
    let url = std::env::var(PG_URL_ENV).ok();
    let required = std::env::var(PG_REQUIRED_ENV).ok();
    match required_switch_decision(url.as_deref(), required.as_deref()) {
        RequiredSwitchDecision::Run(url) => Some(url),
        RequiredSwitchDecision::Fail => panic!(
            "{test}: {PG_URL_ENV} is unset or empty while {PG_REQUIRED_ENV} is 1: this test requires a scratch PostgreSQL server"
        ),
        RequiredSwitchDecision::Skip => {
            eprintln!("{test}: skipped ({PG_URL_ENV} unset or empty and {PG_REQUIRED_ENV} is not 1)");
            None
        }
    }
}
