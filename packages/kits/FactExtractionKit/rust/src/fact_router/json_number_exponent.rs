/// The largest exponent literal, and effective decimal exponent (the power of
/// ten of the first nonzero digit), either way, a number literal both ports
/// read alike may carry. Inside all the `JSON_NUMBER_*` bounds both parsers
/// give the same accept or refuse verdict on every literal measured (generated
/// sweeps of a few hundred thousand literals); Foundation's `JSONSerialization`
/// still misrounds some accepted literals of 19 or more digits, so Swift reads
/// floats both ports must agree on through `JSONDecoder`, which rounds
/// correctly as serde_json does. Swift: `FactJSONKeys.numberBounds.exponent`.
pub const JSON_NUMBER_EXPONENT: i64 = 300;
