//! Opt-in streaming replay of the full recorded finder-loop run.
use fact_extraction_kit::FactExtractionError;
use fact_extraction_kit_providers::fact_finder_loop::{FactFinderLoopParameters, run};
use serde::de::{DeserializeSeed, IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde_json::{json, Value};
use std::{fmt, fs::File, io::BufReader, path::PathBuf};

struct Cases<'a>(&'a FactFinderLoopParameters);
impl<'de> DeserializeSeed<'de> for Cases<'_> {
    type Value = usize;
    fn deserialize<D: serde::Deserializer<'de>>(self, d: D) -> Result<usize, D::Error> {
        d.deserialize_seq(self)
    }
}
impl<'de> Visitor<'de> for Cases<'_> {
    type Value = usize;
    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str("a sequence of recorded cases") }
    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<usize, A::Error> {
        let mut count = 0;
        while let Some(case) = seq.next_element::<Value>()? {
            replay_case(&case, self.0);
            count += 1;
        }
        Ok(count)
    }
}

struct Vector<'a>(&'a FactFinderLoopParameters);
impl<'de> Visitor<'de> for Vector<'_> {
    type Value = (usize, bool);
    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str("a vectors object") }
    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut count = None;
        let mut matched = false;
        while let Some(key) = map.next_key::<String>()? {
            match key.as_str() {
                "cases" => count = Some(map.next_value_seed(Cases(self.0))?),
                "params" => {
                    let params: Value = map.next_value()?;
                    let bytes = serde_json::to_vec(&params).map_err(serde::de::Error::custom)?;
                    let parsed = FactFinderLoopParameters::from_json(&bytes).map_err(serde::de::Error::custom)?;
                    assert_eq!(&parsed, self.0);
                    matched = true;
                }
                _ => { map.next_value::<IgnoredAny>()?; }
            }
        }
        Ok((count.ok_or_else(|| serde::de::Error::missing_field("cases"))?, matched))
    }
}

#[test]
#[ignore = "requires MOOT_FINDER_LOOP_RUN naming the loop-handover run folder"]
fn full_run_replay() {
    let root = PathBuf::from(std::env::var("MOOT_FINDER_LOOP_RUN").expect("MOOT_FINDER_LOOP_RUN must name the loop-handover run folder"));
    let parameters = FactFinderLoopParameters::from_json(&std::fs::read(root.join("PARAMS.json")).unwrap()).unwrap();
    let file = File::open(root.join("vectors/vectors.json")).unwrap();
    let mut decoder = serde_json::Deserializer::from_reader(BufReader::new(file));
    let (count, matched) = serde::Deserializer::deserialize_map(&mut decoder, Vector(&parameters)).unwrap();
    decoder.end().unwrap();
    assert!(matched, "vectors have no params");
    assert_eq!(count, 40);
}

fn replay_case(case: &Value, parameters: &FactFinderLoopParameters) {
    let input = &case["inputs"];
    let memory = input["memory_id"].as_str().unwrap();
    let scores = input["scores"].as_array().unwrap();
    let finder = input["finder_tokens"].as_array().unwrap();
    let tokens = input["input_tokens"].as_array().unwrap();
    let left_out = input["left_out"].as_object().unwrap().keys().cloned().collect();
    let result = run(input["text"].as_str().unwrap(), parameters, &left_out,
        |windows| windows.iter().map(|w| {
            let entry = scores.iter().find(|s| s["lo"] == json!(w.lo) && s["hi"] == json!(w.hi))
                .ok_or_else(|| FactExtractionError::InvalidRequest(format!("{memory}: missing score span ({}, {})", w.lo, w.hi)))?;
            Ok(serde_json::from_value(entry["p"].clone()).unwrap())
        }).collect(),
        |text| finder.iter().find(|v| v["text"] == text).and_then(|v| v["tokens"].as_u64())
            .and_then(|n| usize::try_from(n).ok()).ok_or_else(|| FactExtractionError::InvalidRequest(format!("{memory}: missing finder text {text:?}"))),
        |kind, text| tokens.iter().find(|v| v["kind"] == kind && v["text"] == text).and_then(|v| v["tokens"].as_u64())
            .and_then(|n| usize::try_from(n).ok()).ok_or_else(|| FactExtractionError::InvalidRequest(format!("{memory}: missing input ({kind:?}, {text:?})")))
    ).unwrap();
    let actual = json!({
        "words": result.words.iter().map(|w| json!([w.start,w.end])).collect::<Vec<_>>(),
        "first_wave": result.first_wave.iter().map(|w| json!([w.lo,w.hi])).collect::<Vec<_>>(),
        "peaks": result.peaks.iter().map(|p| json!({"kind":p.kind,"window":p.window,"score":p.score})).collect::<Vec<_>>(),
        "shrink": result.shrink.iter().map(|s| json!({"kind":s.kind,"window":s.window,
            "asks":s.asks.iter().map(|a| json!({"lo":a.lo,"hi":a.hi,"score":a.score})).collect::<Vec<_>>(),
            "result":{"lo":s.result.lo,"hi":s.result.hi,"score":s.result.score}})).collect::<Vec<_>>(),
        "blocks": result.blocks.iter().map(|b| json!({"kind":b.kind,"start":b.start,"end":b.end,"lo":b.lo,"hi":b.hi,"targets":b.targets})).collect::<Vec<_>>(),
        "left_out": result.left_out,
        "payloads": result.payloads.iter().map(|p| json!({"kind":p.kind,"pieces":p.pieces.iter().map(|w| json!([w.lo,w.hi])).collect::<Vec<_>>(),
            "text":p.text,"input_tokens":p.input_tokens,"targets":p.targets,"oversize":p.oversize(),"over_targets":p.over_targets()})).collect::<Vec<_>>()
    });
    assert_eq!(actual, case["expected"], "{memory}");
}

