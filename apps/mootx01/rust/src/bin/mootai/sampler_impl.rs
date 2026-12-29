//! `impl Sampler`: start the sample, then count its marks.

use model_runtime_kit::model_bench;

use super::bench_constants::SAMPLE_SECONDS;
use super::count_sample::count_sample;
use super::sampler::Sampler;

impl Sampler {
    pub(super) fn start() -> Self {
        let file = std::env::temp_dir().join(format!("mootai-sample-{}-{}.txt", std::process::id(), uuid::Uuid::new_v4()));
        let child = std::process::Command::new("/usr/bin/sample")
            .args([std::process::id().to_string(), SAMPLE_SECONDS.to_string(), "-file".into(), file.display().to_string()])
            .stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn().ok();
        Self { child, file }
    }

    pub(super) fn finish(mut self) -> Option<model_bench::ModelBenchStackSample> {
        self.child.as_mut()?.wait().ok()?;
        let text = std::fs::read_to_string(&self.file).ok();
        let _ = std::fs::remove_file(&self.file);
        text.map(|text| count_sample(&text))
    }
}
