// codechi:test zit
//! Vectors 4 and 5: the tunnel stamp reads endpoint tiers up and refuses an undeclared caller tier.

use locus_kit::error::LocusKitError;

use super::support::*;

// --- stamp: the endpoint tier, read up --------------------------------------

/// Vector 4. A tunnel from a Normal caller to two endpoints, one at sensitivity
/// raw `s` and the other Normal. The stored tier is the endpoint tier read up,
/// `tier_up(s)`, whichever endpoint carries the raw.
#[test]
fn stamp_endpoint_tier_is_read_up_on_either_endpoint() {
    let f = fixture("r128-stamp-endpoint");
    let mut mismatches = Vec::new();
    for raw in RAW_RANGE {
        for on_source in [true, false] {
            let hot = capture(&f, &format!("r128 endpoint raw {raw} source {on_source}"), NOW + raw);
            let cold = capture(&f, &format!("r128 cold endpoint raw {raw} source {on_source}"), NOW + raw + 100);
            set_access(&f, &hot, 0, raw);
            set_access(&f, &cold, 0, 0);
            let (source, target) = if on_source { (&hot, &cold) } else { (&cold, &hot) };
            let id = format!("00000000-0000-4000-9000-{:012x}", raw * 2 + i64::from(on_source));
            if let Err(e) = f.estate.add_tunnel(&tunnel(&id, Some(source), Some(target), 0)) {
                mismatches.push(format!("endpoint raw {raw} (source {on_source}): add_tunnel refused: {e}"));
                continue;
            }
            let stored = tunnel_tier(&f, &id);
            if stored != tier_up(raw) {
                mismatches.push(format!(
                    "endpoint raw {raw} (source {on_source}): stored tier {stored}, expected {}",
                    tier_up(raw)
                ));
            }
        }
    }
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}

// --- stamp: the caller's own tier -------------------------------------------

/// Vector 5. A tunnel whose caller tier is raw `a` is written only when `a` is
/// one of the four declared tiers. An undeclared tier is refused with
/// `InvalidContent` and nothing is stored.
#[test]
fn stamp_caller_tier_is_refused_unless_declared() {
    let f = fixture("r128-stamp-caller");
    let mut mismatches = Vec::new();
    for raw in RAW_RANGE {
        let id = format!("00000000-0000-4000-9100-{raw:012x}");
        let result = f.estate.add_tunnel(&tunnel(&id, None, None, raw << 6));
        let declared = TIERS.iter().any(|(_, tier)| *tier == raw);
        match (declared, result) {
            (true, Ok(())) => {
                let stored = tunnel_tier(&f, &id);
                if stored != raw {
                    mismatches.push(format!("caller raw {raw}: stored tier {stored}, expected {raw}"));
                }
            }
            (false, Err(LocusKitError::InvalidContent(_))) => {
                if f.estate.get_tunnel(&id).expect("get tunnel").is_some() {
                    mismatches.push(format!("caller raw {raw}: refused, but a tunnel was stored"));
                }
            }
            (true, other) => mismatches.push(format!("caller raw {raw}: declared, but add_tunnel returned {other:?}")),
            (false, other) => mismatches.push(format!("caller raw {raw}: undeclared, but add_tunnel returned {other:?}")),
        }
    }
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}
