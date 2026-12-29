use std::fs;
use std::io::Write;
use std::path::Path;
use std::time::Duration;

use harness::hardware;

use super::measurement::Measurement;
use super::op::Op;

fn git_short_sha() -> Option<String> {
    let out = std::process::Command::new("git")
        .args(["rev-parse", "--short", "HEAD"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8(out.stdout).ok()?;
    let trimmed = s.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

pub(crate) fn write_json(
    measurements: &[Measurement],
    path: &Path,
    op: Op,
    seed: u64,
    warmup: Duration,
    measure: Duration,
    quick: bool,
) -> std::io::Result<()> {
    let now = chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();
    let date = chrono::Utc::now().format("%Y-%m-%d").to_string();
    let hw = hardware::tag();
    let sha = git_short_sha().unwrap_or_else(|| "unknown".to_string());

    let f = fs::File::create(path)?;
    let mut w = std::io::BufWriter::new(f);
    writeln!(w, "{{")?;
    writeln!(w, "  \"schema_version\": \"2\",")?;
    writeln!(w, "  \"language\": \"rust\",")?;
    writeln!(w, "  \"op\": \"{}\",", op.as_str())?;
    writeln!(w, "  \"date\": \"{}\",", date)?;
    writeln!(w, "  \"generated_at\": \"{}\",", now)?;
    writeln!(w, "  \"hardware_tag\": \"{}\",", hw)?;
    writeln!(w, "  \"commit_sha\": \"{}\",", sha)?;
    writeln!(w, "  \"seed\": \"0x{:016x}\",", seed)?;
    writeln!(w, "  \"timing\": {{")?;
    writeln!(w, "    \"warmup_ms\": {},", warmup.as_millis())?;
    writeln!(w, "    \"measure_ms\": {},", measure.as_millis())?;
    writeln!(w, "    \"quick_mode\": {}", quick)?;
    writeln!(w, "  }},")?;
    writeln!(w, "  \"platform\": {{")?;
    writeln!(w, "    \"arch\": \"{}\",", moot_math_speedtest::platform_arch())?;
    writeln!(w, "    \"os\":   \"{}\"", std::env::consts::OS)?;
    writeln!(w, "  }},")?;
    writeln!(w, "  \"measurements\": [")?;
    for (i, m) in measurements.iter().enumerate() {
        let comma = if i + 1 < measurements.len() { "," } else { "" };
        // Per-element timing (best-case: ns_min / batch_size).
        let ns_per_element = if m.batch_size > 0 {
            m.ns_min as f64 / m.batch_size as f64
        } else {
            0.0
        };
        writeln!(
            w,
            "    {{ \"kernel\": \"{}\", \"batch_size\": {}, \"mode\": \"{}\", \
              \"iterations\": {}, \"ns_per_call_min\": {}, \
              \"ns_per_call_mean\": {}, \"ns_per_call_stddev\": {}, \
              \"ns_per_element_min\": {:.3} }}{}",
            m.kernel.as_str(),
            m.batch_size,
            m.mode.as_str(),
            m.iterations,
            m.ns_min,
            m.ns_mean,
            m.ns_stddev,
            ns_per_element,
            comma
        )?;
    }
    writeln!(w, "  ]")?;
    writeln!(w, "}}")?;
    Ok(())
}
