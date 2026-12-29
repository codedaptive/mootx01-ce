// codechi:test zit
// context_synthesizer/make_key_insights_gate_tests.rs
//
// Tests of the provenance sensitivity gate in `make_key_insights`.

use super::*;

fn row(content: &str) -> DrawerRow {
    DrawerRow {
        id: format!("id-{content}"),
        content: content.to_string(),
    }
}

fn meta(provenance: i64) -> DrawerRowMeta {
    DrawerRowMeta {
        provenance,
        ..DrawerRowMeta::default()
    }
}

/// Each whole provenance word is admitted only when its sensitivity field
/// (bits 30-35) is Normal (0) or Elevated (16).
/// Swift twin: keyInsightsGateAdmitsOnlyNormalAndElevated
#[test]
fn key_insights_gate_admits_only_normal_and_elevated() {
    let cases: [(i64, bool); 9] = [
        (0, true),           // normal
        (16 << 30, true),    // elevated
        (32 << 30, false),   // restricted
        (48 << 30, false),   // secret
        (1 << 30, false),    // undeclared raw 1
        (15 << 30, false),   // undeclared raw 15
        (40 << 30, false),   // undeclared raw 40
        (-1, false),         // every bit set: field reads 63, undeclared
        (1i64 << 36, true),  // bit above the field; field reads 0, normal
    ];
    for (provenance, admitted) in cases {
        let got = make_key_insights(&[row("excerpt line\nbody")], &[meta(provenance)], 1);
        let want: Vec<String> = if admitted {
            vec!["excerpt line".to_string()]
        } else {
            vec![]
        };
        assert_eq!(got, want, "provenance {provenance:#x}");
    }
}

/// The gate runs after the take: a refused row inside the cut is not
/// replaced by an admissible row below it.
#[test]
fn key_insights_gate_takes_then_filters() {
    let rows = [row("first"), row("second"), row("third")];
    let metas = [meta(32 << 30), meta(0), meta(0)];
    assert_eq!(make_key_insights(&rows, &metas, 2), vec!["second".to_string()]);
}
