use serde_json::Value;

/// A JSON value whose objects keep the FIRST value of a repeated key, so a
/// record reads the same to every reader (`serde_json::Value` keeps the last).
/// Numbers keep their literal form, so a float token is never read as an
/// integer.
pub struct FirstWinsValue(pub Value);
