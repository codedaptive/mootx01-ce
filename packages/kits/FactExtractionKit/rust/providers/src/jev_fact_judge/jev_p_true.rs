use super::{JevHttpResponse, JevJudgeFailure, JEV_MAXIMUM_RESPONSE_BYTES, JEV_QUESTION};

/// Jev's p(true) in `response`: `answers.stated.noul` of a 200 answer.
/// 429 is `RateLimited`, a 3xx `Redirect`, any other non-200 `Status`, a body
/// past the cap `Oversized`, and a body that is not a JSON object holding a
/// finite number in [0, 1] at that path `Malformed`. Swift twin:
/// `JevRequest.pTrue(from:)`.
pub fn jev_p_true(response: &JevHttpResponse) -> Result<f64, JevJudgeFailure> {
    match response.status {
        200 => {}
        429 => return Err(JevJudgeFailure::RateLimited),
        300..=399 => return Err(JevJudgeFailure::Redirect),
        other => return Err(JevJudgeFailure::Status(other)),
    }
    if response.body.len() > JEV_MAXIMUM_RESPONSE_BYTES {
        return Err(JevJudgeFailure::Oversized);
    }
    let root: serde_json::Value = serde_json::from_slice(&response.body).map_err(|_| JevJudgeFailure::Malformed)?;
    let value = root.get("answers").and_then(|answers| answers.get(JEV_QUESTION)).and_then(|stated| stated.get("noul"))
        .filter(|noul| noul.is_number()).and_then(serde_json::Value::as_f64).ok_or(JevJudgeFailure::Malformed)?;
    if !value.is_finite() || !(0.0..=1.0).contains(&value) {
        return Err(JevJudgeFailure::Malformed);
    }
    Ok(value)
}
