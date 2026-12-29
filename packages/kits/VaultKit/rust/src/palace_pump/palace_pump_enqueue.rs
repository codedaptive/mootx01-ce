use super::{CheckpointQueue, PalacePump, PalacePumpError, PumpJobPayload};
use crate::note_ir::NoteIR;
use crate::palace_pump_mapping;

impl PalacePump {
    /// Enqueue every note as a checkpoint job whose payload is its built
    /// `add_drawer` arguments (envelope already folded in). Returns the number
    /// enqueued. A crash after this point resumes from the queue.
    pub fn enqueue(
        &self,
        queue: &mut CheckpointQueue,
        notes: &[NoteIR],
    ) -> Result<usize, PalacePumpError> {
        let mut count = 0;
        for note in notes {
            let args = palace_pump_mapping::make_args(note)
                .map_err(|e| PalacePumpError::Mapping(e.to_string()))?;
            queue.send(&PumpJobPayload::from_args(&args))?;
            count += 1;
        }
        Ok(count)
    }
}
