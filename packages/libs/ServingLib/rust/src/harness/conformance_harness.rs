use serde_json::Value;

use super::case_expectation::CaseExpectation;
use super::{CaseDifference, ConformanceReport, ConformanceVectorFolder, HarnessError};
use crate::FramePort;

const CASE_FILE_FORMAT: &str = "serving-conformance-v1";

pub struct ConformanceHarness;

struct Case {
    file: String,
    name: String,
    request: Vec<u8>,
    expect: CaseExpectation,
}

impl ConformanceHarness {
    pub fn run_folder(
        port: &dyn FramePort,
        folder: &dyn ConformanceVectorFolder,
    ) -> Result<ConformanceReport, HarnessError> {
        let mut cases = Vec::new();
        for (file, bytes) in folder.vector_files()? {
            let file_cases = case_file(&file, &bytes)
                .map_err(|reason| HarnessError::InvalidCaseFile { file: file.clone(), reason })?;
            cases.extend(file_cases);
        }
        if cases.is_empty() {
            return Err(HarnessError::NoCases);
        }
        let cases_run = cases.len();
        let differing = cases
            .into_iter()
            .filter_map(|case| {
                let detail = match port.post_frame(&case.request) {
                    Ok(reply) => case.expect.difference(&reply),
                    Err(error) => Some(format!("post failed: {error}")),
                }?;
                Some(CaseDifference { file: case.file, case: case.name, detail })
            })
            .collect();
        Ok(ConformanceReport { cases_run, differing })
    }
}

fn case_file(file: &str, bytes: &[u8]) -> Result<Vec<Case>, String> {
    let document = serde_json::from_slice::<Value>(bytes).map_err(|_| "not JSON".to_string())?;
    if document.get("format").and_then(Value::as_str) != Some(CASE_FILE_FORMAT) {
        return Err(format!("format is not {CASE_FILE_FORMAT}"));
    }
    let cases = document.get("cases").and_then(Value::as_array).ok_or("no cases array")?;
    cases.iter().enumerate().map(|(index, case)| parse_case(file, index, case)).collect()
}

fn parse_case(file: &str, index: usize, case: &Value) -> Result<Case, String> {
    let (Some(name), Some(expect)) =
        (case.get("name").and_then(Value::as_str), case.get("expect").and_then(Value::as_object))
    else {
        return Err(format!("case {index} needs name, expect and one of request or requestBytes"));
    };
    let request = match (case.get("request"), case.get("requestBytes")) {
        (Some(_), Some(_)) => return Err(format!("case {name} has both request and requestBytes")),
        (None, None) => return Err(format!("case {index} needs name, expect and one of request or requestBytes")),
        (Some(request), None) => serde_json::to_vec(request).map_err(|error| format!("case {name}: {error}"))?,
        (None, Some(bytes)) => {
            bytes.as_str().ok_or(format!("case {name} requestBytes is not a string"))?.as_bytes().to_vec()
        }
    };
    Ok(Case {
        file: file.to_string(),
        name: name.to_string(),
        request,
        expect: CaseExpectation::parse(name, expect)?,
    })
}
