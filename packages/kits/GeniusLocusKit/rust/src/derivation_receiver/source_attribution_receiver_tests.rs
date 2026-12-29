// codechi:test rit
//! The receiver revalidates source attribution proofs and short-quote values.

use crate::derivations::{DerivationIdentity, DerivationOutcome, DerivationResult, DerivationSourceSnapshot, SourceRevision};
use fact_extraction_kit::{CanonicalFactInput, CanonicalFactNormalizer, FactCandidate, FactShapeCatalog};
use std::collections::BTreeMap;
use super::validate_artifact::validate_artifact;
use crate::derivations::{WorkKey,DerivationArtifactRef,DerivationCoverage};
use fact_extraction_kit::{SourceAttributionProof,FactSourceSpan,FactAssertionKind,CanonicalFactPolarity,CanonicalFactModality};
#[test]
fn receiver_revalidates_source_attribution_and_short_quote_values() {
    let text=format!("assistant: {}\nTry daily stretching.","context ".repeat(160));
    let digest=SourceAttributionProof::digest_source(&text);
    let proof=SourceAttributionProof::create_in_chunk(&text,"Try daily stretching.","assistant",&digest,&FactSourceSpan{start:0,end:text.chars().count(),start_utf8_byte:0,end_utf8_byte:text.len()}).unwrap();
    let revision=SourceRevision::new("estate","source",&digest,"content-kind:0");
    let snapshot=DerivationSourceSnapshot::new(revision.clone(),&text,true,true);
    let work=WorkKey::new(revision,"fact-extraction","canonical-shaped-grounded-v1",FactShapeCatalog::CATALOG_ID,"proof-test");
    let candidate=FactCandidate{source_attribution_proof:Some(proof.clone()),subject:"assistant".into(),predicate:"instructed".into(),object:"daily stretching".into(),evidence_quote:"Try daily stretching.".into(),confidence:1.,assertion_kind:FactAssertionKind::Asserted,search_aliases:vec![]};
    let value=CanonicalFactNormalizer::normalize(CanonicalFactInput{candidate:&candidate,polarity:CanonicalFactPolarity::Positive,modality:CanonicalFactModality::Factual,attribution:Some("assistant".into())}).unwrap();
    let fact=serde_json::json!({"id":"fact","filedAt":0.0,"sourceDrawerID":"source","sourceDigest":digest,"subject":"assistant","predicate":"instructed","object":"daily stretching","evidenceQuote":"Try daily stretching.","evidenceStartUTF8Byte":proof.evidence_span.start_utf8_byte,"evidenceEndUTF8Byte":proof.evidence_span.end_utf8_byte,"operationalBitmap":0,
        // The source is ASCII, so the scalar offsets equal the byte offsets.
        "evidenceStart":proof.evidence_span.start_utf8_byte,"evidenceEnd":proof.evidence_span.end_utf8_byte,
        "extractionSchemaVersion":"canonical-facts-v1","extractorModelID":"model","extractorModelVersion":"1"});
    let payload=serde_json::json!({"facts":[fact],"canonicalValues":{"fact":value}});
    let evaluate=|payload:&serde_json::Value|{
        let bytes=serde_json::to_vec(payload).unwrap();let reference=DerivationArtifactRef::new("canonical-facts-v1","kg-canonical-facts.v1",1,DerivationIdentity::raw_digest(&bytes),bytes.len() as i64,1);
        let result=DerivationResult::new(work.clone(),"peer","model@1","recipe","quality",DerivationOutcome::Partial,DerivationCoverage::new(vec!["assistant_info".into()],BTreeMap::new(),vec![],false,None),vec![reference],1).unwrap();
        validate_artifact(&result,&BTreeMap::from([("canonical-facts-v1".into(),bytes)]),&snapshot,None)
    };
    assert!(evaluate(&payload));
    for field in ["digest","speaker","header","evidence","object","subject","version"] {
        let mut forged=payload.clone();match field {
            "digest"=>forged["canonicalValues"]["fact"]["sourceAttributionProof"]["sourceDigest"]="0".repeat(64).into(),
            "speaker"=>forged["canonicalValues"]["fact"]["sourceAttributionProof"]["speaker"]="user".into(),
            "header"=>forged["canonicalValues"]["fact"]["sourceAttributionProof"]["headerSpan"]["startUtf8Byte"]=1.into(),
            "evidence"=>forged["canonicalValues"]["fact"]["sourceAttributionProof"]["evidenceSpan"]["endUtf8Byte"]=1.into(),
            "object"=>forged["facts"][0]["object"]="invented medicine".into(),
            "subject"=>forged["facts"][0]["subject"]="unmentioned person".into(),
            _=>forged["canonicalValues"]["fact"]["payload_version"]=1.into(),
        }assert!(!evaluate(&forged),"{field}");
    }
    // An absent `operationalBitmap` is 0 (asserted) and a reserved raw (5) is
    // asserted, both accepted; contradicted (3) is checked as inferred, which
    // this asserted value is not.
    let mut absent=payload.clone();absent["facts"][0].as_object_mut().unwrap().remove("operationalBitmap");
    assert!(evaluate(&absent));
    let mut reserved=payload.clone();reserved["facts"][0]["operationalBitmap"]=(5<<4).into();
    assert!(evaluate(&reserved));
    let mut contradicted=payload.clone();contradicted["facts"][0]["operationalBitmap"]=(3<<4).into();
    assert!(!evaluate(&contradicted));
    // An inferred value: carried on an inferred (1) or a contradicted (3)
    // fact it is accepted, on an asserted (0) fact refused.
    let inferred_candidate=FactCandidate{assertion_kind:FactAssertionKind::Inferred,..candidate.clone()};
    let inferred=CanonicalFactNormalizer::normalize(CanonicalFactInput{candidate:&inferred_candidate,polarity:CanonicalFactPolarity::Positive,modality:CanonicalFactModality::Factual,attribution:Some("assistant".into())}).unwrap();
    for (raw,accepted) in [(1,true),(3,true),(0,false)] {
        let mut case=payload.clone();
        case["canonicalValues"]["fact"]=serde_json::to_value(&inferred).unwrap();
        case["facts"][0]["operationalBitmap"]=(raw<<4).into();
        assert_eq!(evaluate(&case),accepted,"raw {raw}");
    }
}
