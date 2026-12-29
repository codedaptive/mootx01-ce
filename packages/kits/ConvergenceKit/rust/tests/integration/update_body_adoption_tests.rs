// These tests open real SQLite estates, and those that call `outbound` also wait on the Federation observer drain, which reads a clock, so they are integration tests (rule 11) and run with GROUP=integration.

mod absent_and_held_rows;
mod support;
mod update_round_trip;
