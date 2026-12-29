use std::fs;
use std::io::Write;
use std::path::Path;

use harness::hardware;

use super::chrono_date::chrono_date;
use super::measurement::Measurement;

pub(crate) fn write_report(
    out: &Path,
    seed: u64,
    quick: bool,
    measurements: &[Measurement],
) -> std::io::Result<()> {
    if let Some(parent) = out.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut f = fs::File::create(out)?;
    let date = chrono_date();
    let hw = hardware::tag();
    let (warmup_ms, measure_ms) = if quick { (5, 20) } else { (50, 200) };
    writeln!(f, "{{")?;
    writeln!(f, "  \"schema_version\": \"ml-1\",")?;
    writeln!(f, "  \"language\": \"rust\",")?;
    writeln!(f, "  \"op\": \"substrate_ml\",")?;
    writeln!(f, "  \"date\": \"{}\",", date)?;
    writeln!(f, "  \"hardware_tag\": \"{}\",", hw)?;
    writeln!(f, "  \"seed\": \"0x{:016x}\",", seed)?;
    writeln!(f, "  \"timing\": {{")?;
    writeln!(f, "    \"warmup_ms\": {},", warmup_ms)?;
    writeln!(f, "    \"measure_ms\": {},", measure_ms)?;
    writeln!(f, "    \"quick_mode\": {}", quick)?;
    writeln!(f, "  }},")?;
    writeln!(f, "  \"measurements\": [")?;
    for (i, m) in measurements.iter().enumerate() {
        let comma = if i + 1 < measurements.len() { "," } else { "" };
        writeln!(f, "    {{ \"algorithm\": \"{}\", \"params\": \"{}\", \"iterations\": {}, \"ns_per_call_min\": {}, \"ns_per_call_mean\": {}, \"ns_per_call_stddev\": {} }}{}",
            m.algorithm, m.params, m.iterations, m.ns_per_call_min, m.ns_per_call_mean, m.ns_per_call_stddev, comma)?;
    }
    writeln!(f, "  ]")?;
    writeln!(f, "}}")?;
    Ok(())
}
