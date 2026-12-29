// settle_proposed_keys.rs
//
// Settles REM-THETA's proposed keys against the pairs that now have an active
// tunnel. A proposal whose pair has an active tunnel is settled: the tunnel
// suppresses the pair from here on, so the key is dropped. A key whose
// tunnel later goes away is then free to be proposed again.

use std::collections::BTreeSet;

/// Removes from `proposed` every key in `active_tunnel_keys`.
pub(super) fn settle_proposed_keys(
    proposed: &mut BTreeSet<String>,
    active_tunnel_keys: &BTreeSet<String>,
) {
    proposed.retain(|key| !active_tunnel_keys.contains(key));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(keys: &[&str]) -> BTreeSet<String> {
        keys.iter().map(|key| (*key).to_string()).collect()
    }

    #[test]
    fn shared_keys_are_removed() {
        let mut proposed = set(&["a|b", "c|d", "e|f"]);
        settle_proposed_keys(&mut proposed, &set(&["a|b", "e|f", "x|y"]));
        assert_eq!(proposed, set(&["c|d"]));
    }

    #[test]
    fn disjoint_keys_are_unchanged() {
        let mut proposed = set(&["a|b", "c|d"]);
        settle_proposed_keys(&mut proposed, &set(&["e|f"]));
        assert_eq!(proposed, set(&["a|b", "c|d"]));
    }

    #[test]
    fn empty_sets() {
        let mut proposed = set(&[]);
        settle_proposed_keys(&mut proposed, &set(&["a|b"]));
        assert_eq!(proposed, set(&[]));

        let mut proposed = set(&["a|b"]);
        settle_proposed_keys(&mut proposed, &set(&[]));
        assert_eq!(proposed, set(&["a|b"]));
    }

    #[test]
    fn remaining_keys_are_proposed_and_not_active() {
        let cases: [(&[&str], &[&str]); 5] = [
            (&["a|b", "c|d"], &["c|d"]),
            (&["a|b", "c|d", "e|f"], &["a|b", "c|d", "e|f"]),
            (&["m|n"], &["a|b", "m|o"]),
            (&["a|b", "b|c", "c|d", "d|e"], &["b|c", "d|e", "z|z"]),
            (&[], &[]),
        ];
        for (proposed_in, active_in) in cases {
            let original = set(proposed_in);
            let active = set(active_in);
            let mut proposed = original.clone();
            settle_proposed_keys(&mut proposed, &active);
            for key in &proposed {
                assert!(original.contains(key), "{key} was not proposed");
                assert!(!active.contains(key), "{key} has an active tunnel");
            }
            for key in &original {
                assert!(
                    proposed.contains(key) || active.contains(key),
                    "{key} was dropped without an active tunnel"
                );
            }
        }
    }
}
