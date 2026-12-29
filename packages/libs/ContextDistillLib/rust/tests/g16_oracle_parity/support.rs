//! Loading, running and reporting for the G-16 oracle parity sections.

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::sync::OnceLock;

use serde_json::Value;

/// Shares the oracle `sections` within a test process, locating the file via CARGO_MANIFEST_DIR.
pub(super) fn load_sections() -> &'static Value {
    /// Retains the sections after the document's first successful parse.
    static SECTIONS: OnceLock<Value> = OnceLock::new();
    SECTIONS.get_or_init(|| {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../Tests/ContextDistillLibTests/Vectors/g16-oracle-parity.json");
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("failed to read {}: {}", path.display(), e));
        let doc: Value = serde_json::from_str(&text).expect("g16-oracle-parity.json is valid JSON");
        doc["sections"].clone()
    })
}

/// The cases of one section in file order. Fails if the section is missing or empty, so a
/// renamed section cannot pass by iterating over nothing.
pub(super) fn cases(sections: &Value, name: &str) -> Vec<Value> {
    let found = sections[name]
        .as_array()
        .unwrap_or_else(|| panic!("section `{name}` is missing from g16-oracle-parity.json"));
    assert!(!found.is_empty(), "section `{name}` has no cases");
    found.clone()
}

/// Compact JSON for a mismatch message, capped so one line stays readable.
fn show(value: &Value) -> String {
    const CAP: usize = 240;
    let text = value.to_string();
    if text.chars().count() <= CAP {
        text
    } else {
        let head: String = text.chars().take(CAP).collect();
        format!("{head}...")
    }
}

/// The message of a panic payload, for a case that panicked instead of returning.
fn panic_text(payload: Box<dyn std::any::Any + Send>) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|s| s.to_string())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "non-string panic payload".to_string())
}

/// Runs `check` on every case. A panic inside `check` counts as that case failing, so one
/// panicking input does not hide the others. The section fails once, after all cases, with
/// the count of differing cases and one line per case.
pub(super) fn run_section(section: &str, cases: &[Value], check: impl Fn(&Value) -> Result<(), String>) {
    let mut failures = Vec::new();
    for case in cases {
        let result = match catch_unwind(AssertUnwindSafe(|| check(case))) {
            Ok(result) => result,
            Err(payload) => Err(format!("panicked: {}", panic_text(payload))),
        };
        if let Err(why) = result {
            let name = case["name"].as_str().unwrap_or("<unnamed>");
            failures.push(format!("  {name}: {why}"));
        }
    }
    if !failures.is_empty() {
        panic!(
            "{section}: {} of {} cases differ from the Python oracle\n{}",
            failures.len(),
            cases.len(),
            failures.join("\n")
        );
    }
}

/// Passes when `got` equals the oracle's expected value; otherwise describes both sides.
pub(super) fn compare(got: Value, want: &Value) -> Result<(), String> {
    if got == *want {
        Ok(())
    } else {
        Err(format!("want {} got {}", show(want), show(&got)))
    }
}

/// Compares named top-level fields one at a time, so the message names each differing field.
pub(super) fn compare_fields(got: &Value, want: &Value, fields: &[&str]) -> Result<(), String> {
    let mut diffs = Vec::new();
    for field in fields {
        if got[*field] != want[*field] {
            diffs.push(format!(
                "{field}: want {} got {}",
                show(&want[*field]),
                show(&got[*field])
            ));
        }
    }
    if diffs.is_empty() {
        Ok(())
    } else {
        Err(diffs.join("; "))
    }
}

/// The string input of a case. Panics if the input is not a JSON string.
pub(super) fn input_str(case: &Value) -> &str {
    case["input"].as_str().expect("case input is a string")
}

/// The code points of `text`, the unit every offset in the vectors counts.
pub(super) fn chars_of(text: &str) -> Vec<char> {
    text.chars().collect()
}
