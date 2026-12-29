// codechi:test zit
//! A frozen serve of a PostgreSQL estate is refused, and both ports print the
//! same stderr line for it (Spec §7.3). This test pins the refusal constant to
//! that line. The test that drives the real entry point in a child process is
//! in the integration program (`tests/integration/frozen_postgres_refusal_line_tests.rs`).

use aria_mcp::estate_registry::FROZEN_POSTGRES_OPEN_REFUSED;

use crate::expected_line::EXPECTED_LINE;

#[test]
fn refusal_constant_is_the_shared_line() {
    assert_eq!(FROZEN_POSTGRES_OPEN_REFUSED, EXPECTED_LINE);
}
