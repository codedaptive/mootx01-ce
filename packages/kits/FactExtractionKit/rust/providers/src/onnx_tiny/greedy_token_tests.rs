// codechi:test zut
use super::*;

#[test]
fn greedy_token_takes_the_largest_logit() {
    let rows: [(&str, &[f32], Option<u32>); 4] = [
        ("largest in the middle", &[0.1, 2.5, -1.0], Some(1)),
        ("a tie keeps the first", &[3.0, 1.0, 3.0], Some(0)),
        ("all negative", &[-4.0, -2.0, -3.0], Some(1)),
        ("no logits", &[], None),
    ];
    for (name, logits, expected) in rows {
        assert_eq!(greedy_token(logits), expected, "{name}");
    }
}
