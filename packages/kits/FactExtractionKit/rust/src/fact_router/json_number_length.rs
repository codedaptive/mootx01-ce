/// The most digit characters, integer and fraction together, a number literal
/// both ports read alike may carry: 24, including leading zeros but excluding
/// the sign, decimal point, and exponent characters. Foundation refuses a long
/// run of leading fraction zeros (`0.000…1`) that serde_json reads; this is the
/// reason for the limit. Swift: `FactJSONKeys.numberBounds.length`.
pub const JSON_NUMBER_LENGTH: usize = 24;
