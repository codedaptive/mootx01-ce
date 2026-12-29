// matrix/record_store/cell_rows.rs — encodes a tier's cells as rows and decodes
// a stored coordinate.

use base64::{engine::general_purpose::STANDARD, Engine};
use persistence_kit::*;

use crate::matrix::record_store::helpers::{corrupt, text, values, Values};
use crate::matrix::record_store::{string, MatrixRecordError};
use crate::audit::UnifiedAuditValue;
use crate::matrix::{MatrixTier, MatrixValueCoord};

fn parts(c: &MatrixValueCoord) -> [String; 3] {
    let (kind, value) = match &c.value {
        UnifiedAuditValue::Null => ("null", String::new()),
        UnifiedAuditValue::Bitmap(n) => ("bitmap", n.to_string()),
        UnifiedAuditValue::Integer(n) => ("integer", n.to_string()),
        UnifiedAuditValue::StringValue(s) => ("string", s.clone()),
        UnifiedAuditValue::Bytes(b) => ("bytes", STANDARD.encode(b)),
    };
    [c.field_path.clone(), kind.into(), value]
}
pub(super) fn coord(v: &Values, prefix: &str) -> Result<MatrixValueCoord, MatrixRecordError> {
    let payload = string(v, &format!("{prefix}_value"))?;
    let value = match string(v, &format!("{prefix}_kind"))?.as_str() {
        "null" => UnifiedAuditValue::Null,
        "bitmap" => UnifiedAuditValue::Bitmap(payload.parse().map_err(|_| corrupt("invalid bitmap"))?),
        "integer" => {
            UnifiedAuditValue::Integer(payload.parse().map_err(|_| corrupt("invalid integer"))?)
        }
        "string" => UnifiedAuditValue::StringValue(payload),
        "bytes" => UnifiedAuditValue::Bytes(
            STANDARD
                .decode(payload)
                .map_err(|_| corrupt("invalid bytes"))?,
        ),
        _ => return Err(corrupt("invalid coordinate kind")),
    };
    Ok(MatrixValueCoord::new(
        string(v, &format!("{prefix}_field"))?,
        value,
    ))
}
pub(super) fn cell_rows(tier: &MatrixTier) -> impl Iterator<Item = Values> + '_ {
    fn row(
        f: &str,
        a: [String; 3],
        b: [String; 3],
        lag: u32,
        count: Option<i64>,
        decay: Option<f64>,
    ) -> Values {
        let key = std::iter::once(f.to_string())
            .chain(a.clone())
            .chain(b.clone())
            .chain(std::iter::once(lag.to_string()))
            .map(|s| format!("{}:{s}", s.len()))
            .collect::<String>();
        values([
            ("cell_id", text(key)),
            ("family", text(f)),
            ("a_field", text(&a[0])),
            ("a_kind", text(&a[1])),
            ("a_value", text(&a[2])),
            ("b_field", text(&b[0])),
            ("b_kind", text(&b[1])),
            ("b_value", text(&b[2])),
            ("lag", TypedValue::Int(lag as i64)),
            (
                "count",
                count.map(TypedValue::Int).unwrap_or(TypedValue::Null),
            ),
            (
                "decayed",
                decay.map(TypedValue::Float).unwrap_or(TypedValue::Null),
            ),
        ])
    }
    let fields = tier.field_presence.iter().map(|(k, n)| {
        row(
            "f",
            [
                k.field_path.clone(),
                "bit".into(),
                k.bit_position.to_string(),
            ],
            [String::new(), String::new(), String::new()],
            0,
            Some(*n),
            None,
        )
    });
    let occurrences = tier
        .co_occurrence
        .keys()
        .chain(
            tier.co_occurrence_decayed
                .keys()
                .filter(|k| !tier.co_occurrence.contains_key(k)),
        )
        .map(|k| {
            let mut a = parts(&k.a);
            let mut b = parts(&k.b);
            if a > b {
                std::mem::swap(&mut a, &mut b);
            }
            row(
                "o",
                a,
                b,
                0,
                tier.co_occurrence.get(k).copied(),
                tier.co_occurrence_decayed.get(k).copied(),
            )
        });
    let temporal = tier
        .temporal_causality
        .keys()
        .chain(
            tier.temporal_causality_decayed
                .keys()
                .filter(|k| !tier.temporal_causality.contains_key(k)),
        )
        .map(|k| {
            row(
                "t",
                parts(&k.source),
                parts(&k.target),
                k.lag_bucket,
                tier.temporal_causality.get(k).copied(),
                tier.temporal_causality_decayed.get(k).copied(),
            )
        });
    fields.chain(occurrences).chain(temporal)
}
