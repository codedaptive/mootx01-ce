// codechi:test rit
//! Pure acceptance of model-proposed verbatim values; native inference is a separate gate.
use fact_extraction_kit::*;
use fact_extraction_kit_providers::{TinyFactTemplateAdapter};
use serde_json::json;
fn check(source:&str,shape:&str,raw:serde_json::Value,expected:Option<(&str,&str)>) {
    let request=ShapedFactRequest::new(FactExtractionRequest {source_id:"fixture".into(),source_digest:"digest".into(),
        source_text:source.into(),eligible_source_spans:vec![FactSourceSpan {start:0,end:source.chars().count(),start_utf8_byte:0,end_utf8_byte:source.len()}],maximum_facts:16},
        FactSourceRevision {estate_id:"fixture".into(),source_id:"fixture".into(),content_digest:"digest".into(),context_revision:"1".into()},
        vec![shape.into()],FactWorkBudget {maximum_input_tokens:6144,maximum_chunks:1,maximum_facts:16,deadline_unix_milliseconds:None});
    let spec=FactExtractorModelSpec {provider_id:"fixture".into(),model_id:"fixture".into(),model_version:"1".into(),schema_version:"fixture".into(),
        extractor_kind:FactExtractorKind::SpecializedModel,maximum_input_characters:12000,maximum_facts_per_source:16};
    let tiny=raw.to_string();
    let providers:Vec<Box<dyn ShapedFactExtractor>>=vec![Box::new(TinyFactTemplateAdapter::new(spec,move|_,_|Ok(tiny.clone())))];
    for provider in providers {
        let result=provider.extract_shaped(&request).unwrap();
        if let Some((subject,object))=expected {
            assert_eq!(result.outcome,ShapedFactOutcome::CompleteWithResults,"source={source:?}: {:?}",result.rejected_reasons);
            let found=&result.canonical_candidates[0];assert_eq!(found.candidate.subject,subject);assert_eq!(found.candidate.object,object);
            assert!(source.contains(&found.candidate.evidence_quote));
        } else {assert!(result.canonical_candidates.is_empty(),"unsafe source accepted: {source}");}
    }
}
#[test]
fn conversational_first_person_values_survive_unrelated_assistant_headings() {
    check("user: By the way, since my birthday was on March 12th, I'm still getting used to this month.\nassistant: Here are recommendations:\nVisit a museum.","birthday",
        json!({"birthdays":[{"person":"I","date":"March 12th"}]}),Some(("user","March 12th")));
    check("user: My brother got me a gift on my birthday, 10th January.\nassistant: Great! Here are graphics cards:","birthday",
        json!({"birthdays":[{"person":"user","date":"10th January"}]}),Some(("user","10th January")));
    check("user: iced. i prefer whole milk\nassistant: Sure thing!", "preference",
        json!({"preferences":[{"person":"I","preference":"whole milk"}],"dislikes":[],"regularly_does":[]}),Some(("user","whole milk")));
}
#[test]
fn local_fiction_and_quoted_directives_remain_excluded() {
    check("user: Help me with a role play.\nassistant: Role Play:\nJack's birthday is June 20.","birthday",
        json!({"birthdays":[{"person":"Jack","date":"June 20"}]}),None);
    check("user: Translate this text: \"I love driving fast cars\"", "preference",
        json!({"preferences":[{"person":"I","preference":"driving fast cars"}],"dislikes":[],"regularly_does":[]}),None);
    check("user: act as Bailey:\nI work at Televero Health", "work",
        json!({"employment":[{"person":"I","employer":"Televero Health"}],"occupations":[],"skills":[]}),None);
}

#[test]
fn native_values_preserve_common_relation_grammar() {
    check("Maya's wedding anniversary is June 20.","anniversary",json!({"anniversary_on":[{"person":"Maya","date":"June 20"}],"married_on":[]}),Some(("Maya","June 20")));
    check("Maya married Leo on July 8, 2018.","anniversary",json!({"anniversary_on":[],"married_on":[{"person":"Maya","date":"July 8, 2018"}]}),Some(("Maya","July 8, 2018")));
    check("Leo is Maya's partner.","relationship",json!({"partner_of":[{"person":"Maya","value":"Leo"}],"related_to":[],"pets":[]}),Some(("Maya","Leo")));
}

#[test]
fn omitted_roles_resolve_only_from_explicit_same_turn_relations() {
    check("assistant: Whole milk or skim milk?\nuser: I prefer whole milk.","preference",
        json!({"preferences":[{"person":"","preference":"whole milk"}],"dislikes":[],"regularly_does":[]}),Some(("user","whole milk")));
    check("assistant: Whole milk or skim milk?\nuser: I prefer whole milk.","preference",
        json!({"preferences":[{"person":"","preference":"skim milk"}],"dislikes":[],"regularly_does":[]}),None);
    check("user: I work at Acme.\nassistant: What is your role?","work",
        json!({"employment":[{"person":"I work at Acme","employer":"Acme"}],"occupations":[],"skills":[]}),Some(("user","Acme")));
    check("Maya works at Acme.","work",
        json!({"employment":[{"person":"","employer":"Acme"}],"occupations":[],"skills":[]}),None);
}

#[test]
fn null_or_duplicated_role_slots_still_require_explicit_turn_evidence() {
    check("user: My birthday is March 12.\nassistant: Happy birthday!","birthday",
        json!({"birthdays":[{"person":null,"date":"March 12"}]}),Some(("user","March 12")));
    check("user: I prefer whole milk.","preference",
        json!({"preferences":[{"person":"whole milk","preference":"whole milk"}],"dislikes":[],"regularly_does":[]}),Some(("user","whole milk")));
}

#[test]
fn real_conversation_birthday_descriptors_require_one_explicit_claim() {
    let jordan="user: I'm planning a trip to Europe in June and I was wondering if you could help me with some travel recommendations. By the way, I just realized that last month refers to February, since my birthday was on March 12th, so I'm still getting used to this new month.\nassistant: Happy belated birthday!";
    check(jordan,"birthday",json!({"birthdays":[{"person":"you","date":"March 12th"}]}),Some(("user","March 12th")));
    let bianca="user: I'm considering building my own gaming PC and I want to know more about the best graphics cards for 144Hz monitors. By the way, I've been playing a lot of games on my PS5 lately, which my brother got me as a gift on my birthday, 10th January.\nassistant: Happy belated birthday!";
    check(bianca,"birthday",json!({"birthdays":[{"person":"brother","date":"10th January"}]}),Some(("user","10th January")));
    check("user: My brother's birthday is March 12th.","birthday",json!({"birthdays":[{"person":"brother","date":"March 12th"}]}),None);
    check("user: My birthday is March 12th and Bob's birthday is March 12th.","birthday",json!({"birthdays":[{"person":"you","date":"March 12th"}]}),None);
    check("user: Imagine that my birthday was on March 12th.","birthday",json!({"birthdays":[{"person":"you","date":"March 12th"}]}),None);
}
