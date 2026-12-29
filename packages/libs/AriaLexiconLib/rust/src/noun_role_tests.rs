// codechi:test zut
use super::*;

#[test]
fn noun_role_wire_strings_round_trip() {
    // Exhaustive matching flags new variants; add them to the table too.
    fn literal(role: NounRole) -> &'static str {
        match role {
            NounRole::Primary => "primary",
            NounRole::Rung => "rung",
            NounRole::Structure => "structure",
            NounRole::Product => "product",
        }
    }
    let cases = [
        (NounRole::Primary, "primary"),
        (NounRole::Rung, "rung"),
        (NounRole::Structure, "structure"),
        (NounRole::Product, "product"),
    ];
    for (role, lit) in cases {
        assert_eq!(literal(role), lit);
        let json = serde_json::to_string(&role).unwrap();
        assert_eq!(json, format!("\"{}\"", lit));
        assert_eq!(serde_json::from_str::<NounRole>(&json).unwrap(), role);
    }
}
