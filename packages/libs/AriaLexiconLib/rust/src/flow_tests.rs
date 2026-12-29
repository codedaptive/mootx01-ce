// codechi:test zut
use super::*;

#[test]
fn flow_wire_strings_round_trip() {
    // Exhaustive matching flags new variants; add them to the table too.
    fn literal(flow: Flow) -> &'static str {
        match flow {
            Flow::CallerDriven => "callerDriven",
            Flow::SubstrateDriven => "substrateDriven",
            Flow::GroundingDriven => "groundingDriven",
        }
    }
    let cases = [
        (Flow::CallerDriven, "callerDriven"),
        (Flow::SubstrateDriven, "substrateDriven"),
        (Flow::GroundingDriven, "groundingDriven"),
    ];
    for (flow, lit) in cases {
        assert_eq!(literal(flow), lit);
        let json = serde_json::to_string(&flow).unwrap();
        assert_eq!(json, format!("\"{}\"", lit));
        assert_eq!(serde_json::from_str::<Flow>(&json).unwrap(), flow);
    }
}
