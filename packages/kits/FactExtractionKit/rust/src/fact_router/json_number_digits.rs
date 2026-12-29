/// The most significant digits a number literal both ports read alike may
/// carry (every digit from the first nonzero one, across the integer and the
/// fraction).
/// Swift: `FactJSONKeys.numberBounds.digits`.
pub const JSON_NUMBER_DIGITS: usize = 17;
