use super::{placement, PalaceDrawerArgs, PUMP_ACTOR};
use crate::note_ir::NoteIR;
use crate::palace_payload_envelope::{self, EnvelopeDecodeError, PalaceEnvelopePayload};

/// Build the `add_drawer` arguments for one note. The unmappable fields are
/// folded into `content` via the envelope codec.
pub fn make_args(note: &NoteIR) -> Result<PalaceDrawerArgs, EnvelopeDecodeError> {
    let (wing, room) = placement(note);
    let payload = PalaceEnvelopePayload::from_note(note);
    let content = palace_payload_envelope::encode(&note.flattened_body(), &payload)?;
    let source_file = if note.stable_source_key.is_empty() {
        "unknown".to_owned()
    } else {
        note.stable_source_key.clone()
    };
    Ok(PalaceDrawerArgs {
        wing,
        room,
        content,
        source_file,
        added_by: PUMP_ACTOR.to_owned(),
    })
}
