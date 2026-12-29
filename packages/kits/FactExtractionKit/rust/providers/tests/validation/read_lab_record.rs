use crate::lab_record::LabRecord;
use serde::Deserialize;
use std::path::Path;

pub fn read_lab_record(lab_dir: &Path) -> LabRecord {
    #[derive(Deserialize)]
    struct Figures { true_passed: usize, false_passed: usize, cut: f64 }
    #[derive(Deserialize)]
    struct ShipRecord { lab_figures: Figures }
    #[derive(Deserialize)]
    struct RunBRow { row_id: String, kind: String, package_p: f64 }

    let ship = std::fs::read(lab_dir.join("ship_record.json")).expect("ship_record.json is unreadable");
    let figures = serde_json::from_slice::<ShipRecord>(&ship).expect("ship_record.json is invalid").lab_figures;
    let run_b = std::fs::read_to_string(lab_dir.join("run_b_scores.jsonl")).expect("run_b_scores.jsonl is unreadable");
    let mut record = LabRecord {
        true_passed: figures.true_passed,
        false_passed: figures.false_passed,
        cut: figures.cut,
        near_true: 0,
        near_false: 0,
        row_ids: Default::default(),
    };
    for line in run_b.lines().filter(|line| !line.trim().is_empty()) {
        let row: RunBRow = serde_json::from_str(line).expect("run_b_scores.jsonl row is invalid");
        if (row.package_p - figures.cut).abs() <= 0.01 {
            if row.kind == "true" { record.near_true += 1 } else { record.near_false += 1 }
        }
        record.row_ids.insert(row.row_id);
    }
    record
}
