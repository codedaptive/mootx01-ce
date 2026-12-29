// codechi:test zut
use super::*;

#[test]
fn sigmoid_is_the_logistic_function() {
    let rows = [("zero", 0.0, 0.5), ("ln 3", 3f64.ln(), 0.75), ("-ln 3", -(3f64.ln()), 0.25)];
    for (case, x, expected) in rows {
        assert!((sigmoid(x) - expected).abs() < 1e-12, "{case}: {}", sigmoid(x));
    }
}
