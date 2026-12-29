// codechi:test rit
// brain/fact_qualification_derivation/work_key_tests.rs — the qualification
// work key's fixture and injective-encoding tests.

use std::collections::BTreeMap;
use fact_extraction_kit::{FactQualificationPolicy, FactQualifier, FactShapeCatalog};

use super::FactQualificationDerivation;
use fact_extraction_kit::{FactExtractionError, FactQualificationMode, FactQualificationRequest, FactQualificationResult};

struct FixtureQualifier { package: String, provider: String, task: String, execution: Option<String> }
impl FactQualifier for FixtureQualifier {
    fn execution_identity(&self) -> Option<String> { self.execution.clone() }
    fn package_id(&self) -> &str { &self.package }
    fn provider_recipe_id(&self) -> &str { &self.provider }
    fn task_recipe_id(&self) -> &str { &self.task }
    fn qualify(&self, _: &FactQualificationRequest) -> Result<FactQualificationResult, FactExtractionError> {
        panic!("the work key never runs the qualifier")
    }
}
fn policy(mode: FactQualificationMode, profile: &str, qualified: bool, languages: Vec<String>, positive: f64, negative: f64)
    -> FactQualificationPolicy {
    FactQualificationPolicy { mode, profile_id: profile.into(), qualified_for_filtering: qualified, languages,
        positive_threshold: positive, negative_threshold: negative }
}

#[test]
fn qualification_work_key_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../Tests/Fixtures/adr032033/P14-qualification-work-key.json")).unwrap();
    assert_eq!(fixture["catalogDigest"], FactShapeCatalog::DIGEST);
    let cases = fixture["cases"].as_array().unwrap();
    assert!(cases.len() >= 13);
    let mut revisions = std::collections::BTreeSet::new();
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let (q, p) = (&case["qualifier"], &case["policy"]);
        let text = |v: &serde_json::Value| v.as_str().unwrap().to_string();
        let qualifier = FixtureQualifier { package: text(&q["packageId"]), provider: text(&q["providerRecipeId"]),
            task: text(&q["taskRecipeId"]), execution: q["executionIdentity"].as_str().map(str::to_string) };
        let mode = match p["mode"].as_str().unwrap() { "filter" => FactQualificationMode::Filter, _ => FactQualificationMode::Shadow };
        let policy = policy(mode, p["profileId"].as_str().unwrap(), p["qualifiedForFiltering"].as_bool().unwrap(),
            p["languages"].as_array().unwrap().iter().map(text).collect(),
            p["positiveThreshold"].as_f64().unwrap(), p["negativeThreshold"].as_f64().unwrap());
        let hint = case["languageHint"].as_str();
        let source = FactQualificationDerivation::policy_source(&qualifier, &policy, hint);
        assert_eq!(String::from_utf8(source).unwrap(), text(&case["policySource"]), "{name}");
        let revision = crate::derivations::SourceRevision::new("estate", "source", "content", "content-kind:0");
        let work = FactQualificationDerivation::work_key_for_revision(revision, &qualifier, &policy, hint);
        assert_eq!(work.target_policy_revision, text(&case["targetPolicyRevision"]), "{name}");
        assert!(revisions.insert(work.target_policy_revision), "{name}: two cases share a key");
    }
}

/// Inputs drawn from the characters that broke the `|` join (`|` `,`),
/// JSON's own specials (`"` `\` `/` and control characters), non-ASCII
/// with two spellings of one letter, and the empty string. Each policy
/// source decodes back to its twelve parts exactly, missing as null and
/// the languages in byte order, and no two distinct inputs share bytes.
#[test]
fn the_policy_source_decodes_back_to_its_inputs_so_no_two_inputs_collide() {
    const PIECES: [&str; 11] = ["a", "|", ",", "/", "\"", "\\", "\n", "\u{1}", "\u{e9}", "e\u{301}", "\u{7f}"];
    let mut state: u64 = 0x2531_2a1d;
    let mut next = |bound: u64| { state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (state >> 33) % bound };
    let word = |next: &mut dyn FnMut(u64) -> u64| (0..next(4)).map(|_| PIECES[next(PIECES.len() as u64) as usize]).collect::<String>();
    let mut seen: BTreeMap<Vec<u8>, serde_json::Value> = BTreeMap::new();
    for _ in 0..3000 {
        let mut parts: Vec<String> = (0..4).map(|_| word(&mut next)).collect();
        let execution = (next(3) > 0).then(|| parts.pop().unwrap());
        let languages: Vec<String> = (0..next(4)).map(|_| word(&mut next)).collect();
        let hint = (next(3) > 0).then(|| word(&mut next));
        let qualified = next(2) == 1;
        let qualifier = FixtureQualifier { package: parts[0].clone(), provider: parts[1].clone(), task: parts[2].clone(),
            execution: execution.clone() };
        let policy = policy(FactQualificationMode::Filter, &word(&mut next), qualified, languages.clone(), 0.75, 0.25);
        let bytes = FactQualificationDerivation::policy_source(&qualifier, &policy, hint.as_deref());
        let decoded: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        let mut sorted = languages.clone(); sorted.sort();
        let expected = serde_json::json!([parts[0], parts[1], parts[2], execution, FactShapeCatalog::DIGEST,
            policy.profile_id, "filter", qualified, sorted, hint, "3fe8000000000000", "3fd0000000000000"]);
        assert_eq!(decoded, expected);
        if let Some(earlier) = seen.insert(bytes, expected.clone()) {
            assert_eq!(earlier, expected, "two distinct inputs share one policy source");
        }
    }
    assert!(seen.len() > 1000);
}
