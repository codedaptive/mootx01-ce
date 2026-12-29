use cognition_kit::composed_recall::ComposedSelect;
use genius_locus_kit::composed_recall_operators::{PickMode, ScoreAggregate, ScoreSignal, UnitThreshold};

use serving_lib::JsonValue;
use crate::v2::codec::V2DecodeResult;

use super::defaults;
use super::object::Object;
use super::optional_bool::optional_bool;
use super::optional_positive::optional_positive;
use super::optional_string::optional_string;
use super::positive::positive;
use super::refuse::refuse;
use super::refuse_allowed::refuse_allowed;
use super::required_number::required_number;
use super::single_key::single_key;
use super::strict_object::strict_object;

// MARK: - Select

/// The select slot: `score`, `aggregate`, `thresholds`, `revisions`, `pick`
/// (required).
pub(super) fn select(value: &JsonValue) -> V2DecodeResult<ComposedSelect> {
    let object = strict_object(value, "select", &["score", "aggregate", "thresholds", "revisions", "pick"])?;
    let mut score: Vec<ScoreSignal> = Vec::new();
    if let Some(score_value) = object.get("score") {
        let items = score_value.as_array().ok_or_else(|| refuse("select.score", "must be an array"))?;
        for (index, item) in items.iter().enumerate() {
            let signal = signal(item, &format!("select.score[{index}]"))?;
            if score.contains(&signal) {
                return Err(refuse(&format!("select.score[{index}]"), &format!("names `{}` more than once", signal.name())));
            }
            score.push(signal);
        }
    }
    let aggregate = match optional_string(object, "aggregate", "select.aggregate")? {
        None => defaults::AGGREGATE,
        Some("max") => ScoreAggregate::Max,
        Some("sum") => ScoreAggregate::Sum,
        Some("mean") => ScoreAggregate::Mean,
        Some(_) => return Err(refuse_allowed("select.aggregate", "must be one of: max, sum, mean", &["max", "sum", "mean"])),
    };
    let mut thresholds: Vec<UnitThreshold> = Vec::new();
    if let Some(thresholds_value) = object.get("thresholds") {
        let items = thresholds_value.as_array().ok_or_else(|| refuse("select.thresholds", "must be an array"))?;
        for (index, item) in items.iter().enumerate() {
            let path = format!("select.thresholds[{index}]");
            let op = threshold(item, &path)?;
            if let UnitThreshold::Floor { signal, .. } | UnitThreshold::TopN { signal, .. } | UnitThreshold::TopBand { signal, .. } = op {
                if !score.contains(&signal) {
                    return Err(refuse(
                        &path,
                        &format!("reads the `{}` column, which select.score does not request", signal.name()),
                    ));
                }
            }
            thresholds.push(op);
        }
    }
    let revisions = optional_bool(object, "revisions", "select.revisions")?.unwrap_or(defaults::REVISIONS);
    let pick = match optional_string(object, "pick", "select.pick")? {
        None => return Err(refuse("select.pick", "is required")),
        Some("latest") => PickMode::Latest,
        Some("trace") => PickMode::Trace,
        Some("change") => PickMode::Change,
        Some(_) => return Err(refuse_allowed("select.pick", "must be one of: latest, trace, change", &["latest", "trace", "change"])),
    };
    Ok(ComposedSelect { score, aggregate, thresholds, revisions, pick })
}

/// One threshold op: exactly one of `floor`, `top_n`, `top_band`,
/// `time_window`, `last_units`.
fn threshold(value: &JsonValue, path: &str) -> V2DecodeResult<UnitThreshold> {
    let (name, body) = single_key(value, path, &["floor", "top_n", "top_band", "time_window", "last_units"])?;
    let inner = format!("{path}.{name}");
    Ok(match name {
        "floor" => {
            let object = strict_object(body, &inner, &["signal", "value"])?;
            UnitThreshold::Floor {
                signal: required_signal(object, &inner)?,
                value: required_number(object, "value", &format!("{inner}.value"))?,
            }
        }
        "top_n" => {
            let object = strict_object(body, &inner, &["signal", "n"])?;
            let n = optional_positive(object, "n", &format!("{inner}.n"))?
                .ok_or_else(|| refuse(&format!("{inner}.n"), "is required"))?;
            UnitThreshold::TopN { signal: required_signal(object, &inner)?, n }
        }
        "top_band" => {
            let object = strict_object(body, &inner, &["signal", "fraction"])?;
            let fraction = required_number(object, "fraction", &format!("{inner}.fraction"))?;
            if !(0.0..=1.0).contains(&fraction) {
                return Err(refuse(&format!("{inner}.fraction"), "must be between 0 and 1"));
            }
            UnitThreshold::TopBand { signal: required_signal(object, &inner)?, fraction }
        }
        "time_window" => UnitThreshold::TimeWindow { seconds: positive(body, &inner)? },
        _ => UnitThreshold::LastUnits { k: positive(body, &inner)? },
    })
}

fn required_signal(object: &Object, path: &str) -> V2DecodeResult<ScoreSignal> {
    let value = object.get("signal").ok_or_else(|| refuse(&format!("{path}.signal"), "is required"))?;
    signal(value, &format!("{path}.signal"))
}

fn signal(value: &JsonValue, path: &str) -> V2DecodeResult<ScoreSignal> {
    match value.as_str() {
        Some("bm25") => Ok(ScoreSignal::Bm25),
        Some("span") => Ok(ScoreSignal::Span),
        Some("fact") => Ok(ScoreSignal::Fact),
        _ => Err(refuse_allowed(path, "must be one of: bm25, span, fact", &["bm25", "span", "fact"])),
    }
}
