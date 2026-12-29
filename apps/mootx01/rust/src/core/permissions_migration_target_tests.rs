// codechi:test zut
use super::*;

#[test]
fn migration_target_moves_only_ask() {
    use Tier::{Allow, Ask, Deny};
    let cases = [
        (Allow, Ask, None),
        (Allow, Deny, None),
        (Allow, Allow, None),
        (Deny, Allow, None),
        (Deny, Ask, None),
        (Deny, Deny, None),
        (Ask, Allow, Some(Allow)),
        (Ask, Deny, Some(Deny)),
        (Ask, Ask, None),
    ];
    let failures: Vec<String> = cases
        .iter()
        .filter_map(|&(current, classified, expected)| {
            let got = migration_target(current, classified);
            (got != expected).then(|| {
                format!("({current:?}, {classified:?}): expected {expected:?}, got {got:?}")
            })
        })
        .collect();
    assert!(failures.is_empty(), "rows failed:\n{}", failures.join("\n"));
}
