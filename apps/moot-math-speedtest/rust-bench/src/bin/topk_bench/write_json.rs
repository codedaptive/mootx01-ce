use std::fs;
use std::io::Write;
use std::time::Duration;

use harness::hardware;

use super::today_date_utc::today_date_utc;
use super::top_k_measurement::TopKMeasurement;

pub(crate) fn write_json(
    ms: &[TopKMeasurement],
    path: &std::path::Path,
    op: &str,
    seed: u64,
    warmup: Duration,
    measure: Duration,
    quick: bool,
) -> std::io::Result<()> {
    let f = fs::File::create(path)?;
    let mut w = std::io::BufWriter::new(f);
    writeln!(w, "{{")?;
    writeln!(w, "  \"schema_version\": \"topk-1\",")?;
    writeln!(w, "  \"language\": \"rust\",")?;
    writeln!(w, "  \"op\": \"{}\",", op)?;
    writeln!(w, "  \"date\": \"{}\",", today_date_utc())?;
    writeln!(w, "  \"hardware_tag\": \"{}\",", hardware::tag())?;
    writeln!(w, "  \"seed\": \"0x{:016x}\",", seed)?;
    writeln!(w, "  \"timing\": {{")?;
    writeln!(w, "    \"warmup_ms\": {},", warmup.as_millis())?;
    writeln!(w, "    \"measure_ms\": {},", measure.as_millis())?;
    writeln!(w, "    \"quick_mode\": {}", quick)?;
    writeln!(w, "  }},")?;
    writeln!(w, "  \"measurements\": [")?;
    for (i, m) in ms.iter().enumerate() {
        let comma = if i + 1 < ms.len() { "," } else { "" };
        writeln!(
            w,
            "    {{ \"kernel\": \"{}\", \"n\": {}, \"k\": {}, \
              \"iterations\": {}, \"ns_per_call_min\": {}, \
              \"ns_per_call_mean\": {}, \"ns_per_call_stddev\": {} }}{}",
            m.kernel.as_str(),
            m.n,
            m.k,
            m.iterations,
            m.ns_min,
            m.ns_mean,
            m.ns_stddev,
            comma
        )?;
    }
    writeln!(w, "  ]")?;
    writeln!(w, "}}")?;
    Ok(())
}
