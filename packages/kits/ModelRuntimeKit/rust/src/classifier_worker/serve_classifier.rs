use std::collections::BTreeMap;
use std::io::{Read, Write};

use crate::protocol::{read_frame_or_eof, write_frame, WorkerRequest};
use crate::{ModelPlacements, ModelRuntimeBackend};
use super::{answer_classifier, ClassifierLoader};

/// Serve frames from `input` to `output` until a clean EOF, then unload every
/// loaded backend. Every response carries the placements `placements`
/// recorded since the last one, so a load's placement reaches the parent with
/// its acknowledgement. Swift twin: `CoreAIClassifierWorkerLoop.serve`.
pub fn serve_classifier(input: &mut impl Read, output: &mut impl Write, load: &mut ClassifierLoader<'_>,
                        placements: &ModelPlacements) -> Result<(), String> {
    let mut backends: BTreeMap<String, Box<dyn ModelRuntimeBackend>> = BTreeMap::new();
    while let Some(request) = read_frame_or_eof::<WorkerRequest>(input)? {
        let response = answer_classifier(&request, &mut backends, load);
        write_frame(output, &response.carrying_placements(placements))?;
    }
    for backend in backends.values_mut() { backend.unload(); }
    Ok(())
}
