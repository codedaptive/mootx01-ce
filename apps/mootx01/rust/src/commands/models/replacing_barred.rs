use model_runtime_kit::ModelComputeUnit;

use super::CompileReport;

const BARRED: &str = " on gpu: barred by an engine refusal";
const ON_GPU: &str = " on gpu: ";

impl CompileReport {
    pub fn is_barred(&self) -> bool {
        self.lines.iter().any(|line| line.ends_with(BARRED))
    }

    pub fn replacing_barred(&self, rerun: &CompileReport) -> CompileReport {
        let rerun_gpu = |model: &str| rerun.lines.iter().find(|line| line.starts_with(&format!("{model}{ON_GPU}"))).cloned();
        let mut lines: Vec<String> = self.lines.iter()
            .map(|line| line.strip_suffix(BARRED).and_then(rerun_gpu).unwrap_or_else(|| line.clone()))
            .collect();
        let known: Vec<&str> = self.lines.iter().map(String::as_str)
            .filter_map(|line| model_of(line).filter(|model| line[model.len()..].starts_with(ON_GPU))).collect();
        lines.extend(rerun.lines.iter()
            .filter(|line| line.split_once(ON_GPU).is_some_and(|(model, _)| !known.contains(&model)))
            .cloned());
        CompileReport { lines }
    }
}

fn model_of(line: &str) -> Option<&str> {
    ModelComputeUnit::ALL.iter().filter_map(|unit| line.find(&format!(" on {}: ", unit.as_str()))).min().map(|end| &line[..end])
}
