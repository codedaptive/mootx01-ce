// codechi:test zit
//! Vectors 6 and 7: the tunnel repair keeps the stored tier read up and refuses an undeclared caller tier.

use locus_kit::error::LocusKitError;

use super::support::*;

// --- repair: the stored tier, read up as a floor ----------------------------

/// Vector 6. A tunnel stored at sensitivity raw `s` (written past the seam, as
/// an off-tier row would be) is repaired with a Normal caller bitmap. The result
/// is `tier_up(s)`, never lower.
#[test]
fn repair_keeps_the_stored_tier_read_up_as_a_floor() {
    let f = fixture("r128-repair-stored");
    let mut mismatches = Vec::new();
    for raw in RAW_RANGE {
        let id = format!("00000000-0000-4000-9200-{raw:012x}");
        f.estate.add_tunnel(&tunnel(&id, None, None, 0)).expect("add tunnel");
        write_bitmap(f.storage.as_ref(), "tunnels", &id, "adjectiveBitmap", raw << 6);
        if let Err(e) = f.estate.stamp_tunnel_adjective_bitmap(&id, 0) {
            mismatches.push(format!("stored raw {raw}: repair with a Normal caller refused: {e}"));
            continue;
        }
        let stored = tunnel_tier(&f, &id);
        if stored != tier_up(raw) {
            mismatches.push(format!("stored raw {raw}: repaired tier {stored}, expected {}", tier_up(raw)));
        }
    }
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}

// --- repair: the caller's own tier ------------------------------------------

/// Vector 7. A repair with caller tier raw `a` is refused unless `a` is one of
/// the four declared tiers. A refused repair leaves the stored bitmap identical;
/// an accepted one stores the caller's tier.
#[test]
fn repair_caller_tier_is_refused_unless_declared_and_leaves_the_row_alone() {
    let f = fixture("r128-repair-caller");
    let mut mismatches = Vec::new();
    for raw in RAW_RANGE {
        let id = format!("00000000-0000-4000-9300-{raw:012x}");
        f.estate.add_tunnel(&tunnel(&id, None, None, 0)).expect("add tunnel");
        let before = f.estate.get_tunnel(&id).expect("get tunnel").expect("tunnel").adjective_bitmap;
        let declared = TIERS.iter().any(|(_, tier)| *tier == raw);
        let result = f.estate.stamp_tunnel_adjective_bitmap(&id, raw << 6);
        let after = f.estate.get_tunnel(&id).expect("get tunnel").expect("tunnel").adjective_bitmap;
        match (declared, result) {
            (true, Ok(())) => {
                if (after >> 6) & 63 != raw {
                    mismatches.push(format!("caller raw {raw}: repaired tier {}, expected {raw}", (after >> 6) & 63));
                }
            }
            (false, Err(LocusKitError::InvalidContent(_))) => {
                if after != before {
                    mismatches.push(format!("caller raw {raw}: refused, but the stored bitmap changed {before} -> {after}"));
                }
            }
            (true, other) => mismatches.push(format!("caller raw {raw}: declared, but repair returned {other:?}")),
            (false, other) => mismatches.push(format!("caller raw {raw}: undeclared, but repair returned {other:?}")),
        }
    }
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}
