// codechi:test zit
use super::*;
use super::test_support::fixture;
#[test]fn saved_date_prefixed_proof_is_visible_without_relaxing_provenance(){
    for prefix in ["Date: 2026-08-01\n", "Date: 2026-08-01\r\n", "prose\n",
        "Date: yesterday\n", "Date: 2026-08-01\nDate: 2026-08-02\n",
        "Date: 2026-08-01\nassistant: other\n", "Date: 2026-08-01\nuser: other\n"] {
        let (_,mut fact,mut value)=fixture("user");
        let source=format!("{prefix}user: I completed a run yesterday.");
        let span=|a:usize,b:usize|serde_json::json!({"start":source[..a].chars().count(),"end":source[..b].chars().count(),"startUtf8Byte":a,"endUtf8Byte":b});
        value.source_attribution_proof=Some(serde_json::json!({"speaker":"user","headerSpan":span(prefix.len(),prefix.len()+5),"evidenceSpan":span(0,source.len()),"sourceDigest":recordsafe_digest(&source)}));
        value.attribution=Some("user".into());fact.subject="user".into();fact.object="I completed a run yesterday.".into();fact.evidence_quote=source.clone();
        let accepted=prefix=="Date: 2026-08-01\n"||prefix=="Date: 2026-08-01\r\n";
        assert_eq!(valid_saved_attribution(&value,&fact,&source),accepted,"{prefix:?}");
        if accepted {
            let mut forged=value.clone();forged.source_attribution_proof.as_mut().unwrap()["headerSpan"]["startUtf8Byte"]=0.into();
            assert!(!valid_saved_attribution(&forged,&fact,&source));
            fact.object="invented marathon".into();assert!(!valid_saved_attribution(&value,&fact,&source));
            fact.object="I completed a run yesterday.".into();fact.subject="assistant".into();assert!(!valid_saved_attribution(&value,&fact,&source));
        }
    }
}
/// A subject of Unicode White_Space only is refused, as the Swift query copy and
/// both receivers refuse it: its token set is empty, so the token rule alone would
/// call it grounded.
#[test]fn saved_blank_subject_is_refused(){
    let (source,mut fact,mut value)=fixture("Utilisateur");
    value.attribution=None;
    assert!(valid_saved_attribution(&value,&fact,&source));
    for blank in [" ","\u{3000}","\u{00a0}\t"] {
        fact.subject=blank.into();
        assert!(saved_grounding_tokens(blank).is_empty());
        assert!(!valid_saved_attribution(&value,&fact,&source),"{blank:?}");
    }
}
#[test]fn saved_spaced_headers_verify_without_weakening_actor_or_span_checks(){
    for spacing in [""," ","\u{00a0}"," \u{00a0}"] {
        let (source,fact,value)=fixture(&format!("Utilisateur{spacing}"));
        assert!(valid_saved_attribution(&value,&fact,&source));
        let restored:KGFactCanonicalValue=serde_json::from_slice(&serde_json::to_vec(&value).unwrap()).unwrap();
        assert!(valid_saved_attribution(&restored,&fact,&source));
        let mut forged=value.clone();let proof=forged.source_attribution_proof.as_mut().unwrap();
        let end=proof["headerSpan"]["endUtf8Byte"].as_u64().unwrap();proof["headerSpan"]["endUtf8Byte"]=(end-1).into();
        assert!(!valid_saved_attribution(&forged,&fact,&source));
        // A valid proof with a template payload attached is refused at any
        // version (ADR-037): template values carry no proof.
        for version in [2,3] {
            let mut both=value.clone();both.payload_version=version;
            both.template_payload=Some(KGFactTemplatePayload{template:"occupation".into(),variant:None,parent:"Test".into(),
                fields:Default::default(),conversation_date:None,speaker:None,source_row_id:"r#0".into(),library_digest:"d".into(),bit:Some(9),confidence:None,finder_confidence:None});
            assert!(!valid_saved_attribution(&both,&fact,&source),"version {version}");
        }
        let mut wrong_actor=fact.clone();wrong_actor.subject="Assistant".into();
        assert!(!valid_saved_attribution(&value,&wrong_actor,&source));
        let mut wrong_attribution=value.clone();wrong_attribution.attribution=Some("Assistant".into());
        assert!(!valid_saved_attribution(&wrong_attribution,&fact,&source));
        let mut wrong_object=fact.clone();wrong_object.object="Kohler".into();
        assert!(!valid_saved_attribution(&value,&wrong_object,&source));
    }
}
#[test]fn saved_spaced_nonheaders_remain_invalid(){
    for label in ["Date ","Date\u{00a0}","Context ","Attribution ","Utilisateur\t"," Utilisateur ","> Utilisateur ","\"Utilisateur\" "] {
        let (source,fact,value)=fixture(label);
        assert!(!valid_saved_attribution(&value,&fact,&source),"accepted {label:?}");
    }
}
