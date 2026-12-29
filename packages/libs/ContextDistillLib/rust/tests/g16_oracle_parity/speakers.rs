// codechi:test zit
//! The speaker sections: known_speaker, speaker_turns, intent_atoms,
//! render_peer_attributed_prose and revision_marker.

use super::speaker_checks::{
    check_known_speaker, check_render, check_revision_marker, check_speaker_turns,
};
use super::support::{cases, compare, input_str, load_sections, run_section};

use context_distill_lib::atoms::intent_atoms;
use serde_json::{json, Value};

/// known_speaker: `atoms::known_speaker`.
#[test]
fn g16_known_speaker() {
    let sections = load_sections();
    run_section(
        "known_speaker",
        &cases(sections, "known_speaker"),
        check_known_speaker,
    );
}

/// speaker_turns: `atoms::speaker_turns`.
#[test]
fn g16_speaker_turns() {
    let sections = load_sections();
    run_section(
        "speaker_turns",
        &cases(sections, "speaker_turns"),
        check_speaker_turns,
    );
}

/// intent_atoms: public `atoms::intent_atoms`, including LF-sensitive answer kinds.
#[test]
fn g16_intent_atoms() {
    let sections = load_sections();
    run_section("intent_atoms", &cases(sections, "intent_atoms"), |case| {
        let result = intent_atoms(input_str(case));
        let actual: Vec<Value> = result.atoms.iter().map(|atom| json!({
            "atom_id": atom.atom_id,
            "start": atom.start,
            "end": atom.end,
            "text": atom.text,
            "kind": atom.kind,
            "speaker": atom.speaker,
            "dependencies": atom.dependencies,
            "hard_required": atom.hard_required,
        })).collect();
        compare(json!(actual), &case["expected"])
    });
}

/// render_peer_attributed_prose: `distiller::render_peer_attributed_prose`.
#[test]
fn g16_render_peer_attributed_prose() {
    let sections = load_sections();
    run_section(
        "render_peer_attributed_prose",
        &cases(sections, "render_peer_attributed_prose"),
        check_render,
    );
}

/// revision_marker: the matched decision, observed through `atoms::intent_atoms`. Spans and
/// matched text are not checked, because no public function returns them.
#[test]
fn g16_revision_marker() {
    let sections = load_sections();
    run_section(
        "revision_marker",
        &cases(sections, "revision_marker"),
        check_revision_marker,
    );
}
