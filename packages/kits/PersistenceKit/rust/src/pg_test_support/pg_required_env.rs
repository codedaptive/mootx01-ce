/// The environment variable that turns a missing server into a failure. Only
/// the exact text "1" counts; "0", "true", " 1", "11" and the rest do not.
pub const PG_REQUIRED_ENV: &str = "POSTGRES_TEST_REQUIRED";
