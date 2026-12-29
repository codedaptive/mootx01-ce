// codechi:test zut
//! Pins `server_count`, the narrowing of `server.rpc_count` and `server.connections`
//! sample values: NaN gives 0, ±inf and out-of-range values saturate at the i64
//! bounds, and finite values truncate toward zero. Swift twin (R-14):
//! `serverCountVectors` in Tests/MootManagerTests/Double+ClampedIntTests.swift.

#[test]
fn server_count_vectors() {
    let rows: [(f64, i64); 9] = [
        (f64::NAN, 0),
        (f64::INFINITY, 9_223_372_036_854_775_807),
        (f64::NEG_INFINITY, -9_223_372_036_854_775_808),
        (1e20, 9_223_372_036_854_775_807),
        (-1e20, -9_223_372_036_854_775_808),
        (42.9, 42),
        (-42.9, -42),
        (9_223_372_036_854_775_808.0, 9_223_372_036_854_775_807),
        (9_223_372_036_854_774_784.0, 9_223_372_036_854_774_784),
    ];
    for (value, expected) in rows {
        assert_eq!(super::server_count::server_count(value), expected, "server count value = {value}");
    }
}
