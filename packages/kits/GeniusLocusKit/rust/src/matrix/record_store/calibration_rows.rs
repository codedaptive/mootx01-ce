// matrix/record_store/calibration_rows.rs — encodes a calibration curve as rows
// and decodes rows back into a registry, validating every bucket.

use persistence_kit::*;
use std::collections::{HashMap, HashSet};

use crate::matrix::record_store::helpers::{corrupt, integer, text, upsert, values};
use crate::matrix::record_store::{string, MatrixRecordError};
use crate::matrix::{MatrixCalibrationBucket, MatrixCalibrationCurve, MatrixCalibrationRegistry};

pub(super) fn write_curve(
    rows: &dyn RowStore,
    id: &str,
    model: &str,
    curve: &MatrixCalibrationCurve,
    time: Option<f64>,
) -> Result<(), MatrixRecordError> {
    if curve.buckets.len() != 20 || time.is_some_and(|t| !t.is_finite()) {
        return Err(corrupt("invalid calibration curve or timestamp"));
    }
    for (i, b) in curve.buckets.iter().enumerate() {
        if b.count < 0 || !b.success_rate.is_finite() || !(0.0..=1.0).contains(&b.success_rate) {
            return Err(corrupt("invalid calibration bucket"));
        }
        upsert(
            rows,
            "matrix_calibration",
            values([
                ("estate_id", text(id.to_lowercase())),
                ("model_id", text(model)),
                ("bucket", TypedValue::Int(i as i64)),
                ("count", TypedValue::Int(b.count as i64)),
                ("success_rate", TypedValue::Float(b.success_rate as f64)),
                (
                    "updated_seconds",
                    time.map(TypedValue::Float).unwrap_or(TypedValue::Null),
                ),
            ]),
            &["estate_id", "model_id", "bucket"],
        )?;
    }
    Ok(())
}
pub(super) fn decode_curves(rows: &[StorageRow]) -> Result<MatrixCalibrationRegistry, MatrixRecordError> {
    let mut registry = MatrixCalibrationRegistry::default();
    let mut seen: HashMap<String, HashSet<usize>> = HashMap::new();
    let mut timestamps: HashMap<String, TypedValue> = HashMap::new();
    for row in rows {
        let v = &row.values;
        let model = string(v, "model_id")?;
        let i = integer(v, "bucket")?;
        let n = integer(v, "count")?;
        let rate = match row.get("success_rate") {
            Some(TypedValue::Float(r)) if r.is_finite() && (0.0..=1.0).contains(r) => *r,
            _ => return Err(corrupt("invalid calibration bucket")),
        };
        if !(0..20).contains(&i)
            || !(0..=i32::MAX as i64).contains(&n)
            || !seen.entry(model.clone()).or_default().insert(i as usize)
        {
            return Err(corrupt("invalid calibration bucket"));
        }
        registry
            .curves
            .entry(model.clone())
            .or_insert_with(MatrixCalibrationCurve::new)
            .buckets[i as usize] = MatrixCalibrationBucket {
            count: n as i32,
            success_rate: rate as f32,
        };
        let stored_timestamp = row
            .get("updated_seconds")
            .cloned()
            .unwrap_or(TypedValue::Null);
        if timestamps
            .get(&model)
            .is_some_and(|old| old != &stored_timestamp)
        {
            return Err(corrupt("inconsistent calibration timestamp"));
        }
        match &stored_timestamp {
            TypedValue::Null => {}
            TypedValue::Float(t) if t.is_finite() => {
                registry.update_timestamps.insert(model.clone(), *t);
            }
            _ => return Err(corrupt("invalid calibration timestamp")),
        }
        timestamps.insert(model, stored_timestamp);
    }
    if seen.values().any(|s| s.len() != 20) {
        return Err(corrupt("incomplete calibration curve"));
    }
    Ok(registry)
}
