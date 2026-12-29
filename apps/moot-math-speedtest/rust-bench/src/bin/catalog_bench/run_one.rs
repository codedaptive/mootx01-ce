use std::fs;
use std::path::Path;
use std::time::Duration;

use harness::{JsonReader, PrimitiveDescriptor};

use super::measure::measure;
use super::measurement::Measurement;

pub(crate) fn run_one(
    desc: PrimitiveDescriptor,
    root: &Path,
    warmup: Duration,
    window: Duration,
) -> Result<Measurement, Box<dyn std::error::Error>> {
    let path = root.join(format!("{}.json", desc.name));
    let contents = fs::read_to_string(&path)
        .map_err(|error| format!("catalog-bench: cannot read {}: {}", path.display(), error))?;
    let file = JsonReader::parse_vector_file(&contents)
        .map_err(|error| format!("catalog-bench: cannot read {}: {}", path.display(), error))?;
    let initial = (desc.validate)(&file)?;
    if !initial.passed {
        return Err(format!("conformance prerequisite failed for {}", desc.name).into());
    }
    let timed = measure(warmup, window, || match (desc.validate)(&file) {
        Ok(result) if result.passed => Ok(result.crc_actual),
        _ => Err(format!("catalog-bench: validation drift in {}", desc.name).into()),
    })?;
    Ok(Measurement {
        primitive: desc.name.into(),
        cookbook_section: desc.cookbook_section.into(),
        cases_per_iteration: file.cases.len(),
        iterations: timed.0,
        ns_per_batch_min: timed.1,
        ns_per_batch_mean: timed.2,
        ns_per_batch_stddev: timed.3,
        ns_per_case_min: if file.cases.is_empty() {
            0.0
        } else {
            timed.1 as f64 / file.cases.len() as f64
        },
    })
}
