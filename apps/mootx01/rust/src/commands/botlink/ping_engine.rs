use serde_json::Value;

use super::{build_frame, is_error_result, parse_pong, Outcome, Transport};

/// `ping`: liveness + identity. One `tools/call moot_estate_ping` plus
/// transport attribution. Success stdout is the shaped object; fields the
/// payload cannot fill are omitted. `toolCount` is never emitted: the ping
/// payload does not carry it, and botLink never invents values.
pub fn ping_engine(transport: &mut Transport) -> Outcome {
    let frame = build_frame(2, "tools/call", &serde_json::json!({
        "name": "moot_estate_ping",
        "arguments": {}
    }));
    let expect_id = Value::Number(2.into());
    match (transport.send)(frame.as_bytes(), Some(&expect_id)) {
        Err(e) => Outcome::failure(&e),
        Ok(None) => Outcome::failure("no response received"),
        Ok(Some(obj)) => {
            if let Some(err) = obj.get("error") {
                return Outcome::failure(&format!("tool error: {err}"));
            }
            let result = match obj.get("result").and_then(|v| if v.is_object() { Some(v) } else { None }) {
                None => return Outcome::failure("no result field in ping response"),
                Some(r) => r,
            };
            if is_error_result(result) {
                // DELIBERATE CHOICE: estate_ping
                // has reachable isError paths (quiesced/draining estate,
                // unmounted estate). Exit 2 is load-bearing — a failed tool
                // must be distinguishable from a dead hop — and stdout is the
                // RAW result object (parseable, carries the server's own error
                // content), NOT the synthesized ok:true/ok:false shape. Do not
                // "fix" this into either shape.
                return Outcome::tool_error(result.clone());
            }
            let mut payload = serde_json::Map::new();
            payload.insert("ok".into(), Value::Bool(true));
            payload.insert("transport".into(), Value::String(transport.kind.clone()));
            if let Some(ep) = &transport.endpoint {
                payload.insert("endpoint".into(), Value::String(ep.clone()));
            }
            if let Some(text) = result
                .get("content")
                .and_then(|c| c.as_array())
                .and_then(|a| a.first())
                .and_then(|o| o.get("text"))
                .and_then(|t| t.as_str())
            {
                let pong = parse_pong(text);
                if let Some(e) = pong.estate { payload.insert("estate".into(), Value::String(e)); }
                if let Some(id) = pong.estate_id { payload.insert("estateId".into(), Value::String(id)); }
                if let Some(b) = pong.build { payload.insert("build".into(), Value::String(b)); }
                // Advisory lines (version_skew / update_available) are diagnostics:
                // they go to stderr, keeping stdout machine JSON only. Not an
                // `advisories` field — the normative ping shape has no such field
                // and botLink never invents values.
                for advisory in pong.advisories {
                    eprintln!("mootx01 botlink: {advisory}");
                }
            }
            Outcome::ok(Value::Object(payload))
        }
    }
}
