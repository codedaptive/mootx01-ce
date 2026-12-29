// codechi:test rit
use fact_extraction_kit::ShapedFactRequest;

use super::bind_exact_values::bind_exact_values;
use super::bind_native_evidence::bind_native_evidence;
use super::bind_speaker_evidence::bind_speaker_evidence;
use super::check_evidence_scope::check_evidence_scope;
use super::check_predicate_evidence_scope::check_predicate_evidence_scope;

#[test]
fn complete_claim_does_not_borrow_next_sentence_negation() {
    for (claim,next) in [
        ("Je travaille maintenant chez Acme comme comptable.","Je n'ai donné aucune date d'emploi."),
        ("I work at Acme!","I do not own a car."),
        ("Ich arbeite bei Acme。","Ich habe keine Termine."),
        ("Trabajo en Acme！","Nunca compré un coche."),
        ("Trabajo en Acme？","Nunca compré un coche."),
    ] {
        let source=format!("Utilisateur : {claim} {next}");
        let end="Utilisateur : ".len()+claim.len();
        assert!(check_evidence_scope(&source[..end],"Utilisateur",claim,"asserted").is_ok());
        // Matching a full sentence also excludes unrelated preceding claims.
        let preceding=format!("Utilisateur : {next} {claim}");
        assert!(check_evidence_scope(&preceding,"Utilisateur",claim,"asserted").is_ok());
    }
}
#[test]
fn unfinished_quotes_keep_same_claim_negation_and_reporting_guards() {
    for (source,status) in [
        ("User: I do not work at Acme. I own a car.","asserted"),
        ("Utilisateur : Je ne travaille pas chez Acme. Je conduis.","asserted"),
        ("Nutzer: Ich arbeite nicht bei Acme。 Danach gehe ich.","asserted"),
        ("User: She said \"I work at Acme\". Next.","asserted"),
        ("User: Imagine I work at Acme. Next.","asserted"),
    ] {
        let end=source.find(['.','。']).unwrap_or(source.len());
        let scope=&source[..end];
        assert!(check_evidence_scope(scope,"User","Acme",status).is_err(),"lost guard for {source}");
    }
    assert!(check_evidence_scope("Utilisateur : Je ne travaille pas chez Acme.","Utilisateur","Acme","negated").is_ok());
    assert!(check_evidence_scope("User: She said \"I work at Acme\".","User","Acme","quoted").is_ok());
    assert!(check_evidence_scope("User: Imagine I work at Acme.","User","Acme","hypothetical").is_ok());
}
#[test]
fn contrastive_value_does_not_borrow_sibling_negation() {
    let text="User: I prefer tea, not coffee.";
    assert!(check_evidence_scope(text,"User","tea","asserted").is_ok());
    assert!(check_evidence_scope(text,"User","coffee","asserted").is_err());
    assert!(check_evidence_scope(text,"User","coffee","negated").is_ok());
    assert!(check_evidence_scope("User: I do not prefer tea, coffee.","User","coffee","asserted").is_err());
    assert!(check_evidence_scope("User: I do not prefer tea.","User","tea","asserted").is_err());
    assert!(check_evidence_scope("User: I prefer not only tea but also coffee.","User","tea","asserted").is_ok());
}
#[test]
fn complete_generic_statements_retain_internal_negation_across_languages() {
    for (subject, claim) in [
        ("Felix", "Felix est mon ami, pas mon partenaire."),
        ("Felix", "Felix ist mein Freund, aber nicht mein Partner."),
        ("Felix", "Felix is my friend, not my partner."),
        ("User", "I dislike coffee, but I am not allergic to it."),
        ("User", "My sister prefers coffee; that is her preference, not mine."),
    ] {
        for punctuation in [true, false] {
            let value = if punctuation { claim } else { claim.trim_end_matches('.') };
            assert!(check_predicate_evidence_scope(claim, subject, value, "asserted", "other_fact").is_ok(), "{claim}");
            let turn = format!("User: I do not own a car. {claim}");
            assert!(check_predicate_evidence_scope(&turn, subject, value, "asserted", "other_fact").is_ok(), "preceding sibling: {claim}");
        }
    }
    // Exact runtime turn: the earlier non-allergy must not reject the
    // independently copied sister-preference sentence after contrast split.
    let turn = "User: I prefer tea to coffee. I dislike coffee, but I am not allergic to it. My sister prefers coffee; that is her preference, not mine.";
    assert!(check_predicate_evidence_scope(turn, "User", "My sister prefers coffee; that is her preference, not mine.", "asserted", "other_fact").is_ok());
}
#[test]
fn generic_statement_scope_keeps_omitted_negation_and_assertion_qualifiers() {
    for (source, value) in [
        ("User: I do not like tea, coffee.", "coffee"),
        ("User: I do not prefer tea.", "tea"),
        ("User: I prefer tea, not coffee.", "coffee"),
        ("User: I do not think Felix is my friend.", "Felix is my friend."),
        ("User: Imagine Felix is my friend.", "Felix is my friend."),
        ("User: She said \"Felix is my friend\".", "Felix is my friend"),
        ("Imagine Felix is my friend.", "Imagine Felix is my friend."),
        ("She said \"Felix is my friend\".", "She said \"Felix is my friend\"."),
    ] {
        assert!(check_predicate_evidence_scope(source, "User", value, "asserted", "other_fact").is_err(), "lost scope: {source}");
    }
    assert!(check_predicate_evidence_scope("User: I prefer tea, not coffee.", "User", "tea", "asserted", "other_fact").is_ok());
    assert!(check_predicate_evidence_scope("She said \"Felix is my friend\".", "User", "She said \"Felix is my friend\".", "quoted", "other_fact").is_ok());
}
#[test]
fn typed_scope_semantics_are_unchanged_by_generic_clause_binding() {
    for (source, value, status) in [
        ("User: I prefer tea, not coffee.", "tea", "asserted"),
        ("User: I prefer tea, not coffee.", "coffee", "asserted"),
        ("User: I prefer tea, not coffee.", "coffee", "negated"),
        ("User: I do not like tea, coffee.", "coffee", "asserted"),
        ("Felix est mon ami, pas mon partenaire.", "Felix est mon ami, pas mon partenaire.", "asserted"),
        ("User: Imagine I work at Acme.", "Acme", "asserted"),
    ] {
        for predicate in ["prefers", "partner_of", "works_at"] {
            assert_eq!(check_predicate_evidence_scope(source, "User", value, status, predicate),
                check_evidence_scope(source, "User", value, status), "typed change: {predicate} {source}");
        }
    }
}
fn spaced_binding_request(text:&str)->ShapedFactRequest {
    use fact_extraction_kit::{FactExtractionRequest,FactSourceSpan,FactSourceRevision,FactWorkBudget,SourceAttributionProof};
    let digest=SourceAttributionProof::digest_source(text);
    ShapedFactRequest::new(FactExtractionRequest{source_id:"source".into(),source_digest:digest.clone(),source_text:text.into(),
        eligible_source_spans:vec![FactSourceSpan{start:19,end:19+text.chars().count(),start_utf8_byte:31,end_utf8_byte:31+text.len()}],maximum_facts:8},
        FactSourceRevision{estate_id:"estate".into(),source_id:"source".into(),content_digest:digest,context_revision:"context".into()},
        vec!["work".into()],FactWorkBudget{maximum_input_tokens:8192,maximum_chunks:1,maximum_facts:8,deadline_unix_milliseconds:None})
}
#[test]
fn spaced_colon_helpers_preserve_literal_binding_and_exact_text() {
    for spacing in [" ","\u{00a0}"," \u{00a0}"] {
        let quote="Émile travaille chez Acme.";
        let text=format!("Préface 日本語\nUtilisateur{spacing}: Bonjour. {quote}");
        let request=spaced_binding_request(&text);
        let (bound,attribution)=bind_exact_values(&request,"Émile","Acme").unwrap();
        assert_eq!(bound,quote);assert_eq!(attribution,"Utilisateur");
        let (evidence,proof)=bind_native_evidence(&request,quote,"Émile","Acme",&attribution).unwrap();
        assert_eq!(evidence,quote);let proof=proof.unwrap();
        let chunk=&request.request.eligible_source_spans[0];
        assert_eq!(&text[proof.header_span.start_utf8_byte-chunk.start_utf8_byte..proof.header_span.end_utf8_byte-chunk.start_utf8_byte],format!("Utilisateur{spacing}:"));
        assert!(bind_native_evidence(&request,quote,"Émile","Acme","Émile").is_err());
        assert_eq!(bind_speaker_evidence(&text,quote,"Utilisateur","").unwrap(),format!("Utilisateur{spacing}: Bonjour. {quote}"));
        assert!(bind_speaker_evidence(&text,quote,"Assistant","").is_err());
    }
}
#[test]
fn helper_whitespace_acceptance_does_not_remove_header_guards() {
    for label in ["Date ","Date\u{00a0}","Attribution "," Utilisateur ","Utilisateur\t","> Utilisateur ","\"Utilisateur\" "] {
        let text=format!("{label}: Bonjour. Je travaille chez Acme.");
        assert!(bind_speaker_evidence(&text,"Je travaille chez Acme.","Utilisateur","").is_err());
        assert!(bind_exact_values(&spaced_binding_request(&text),"Utilisateur","Acme").is_err(),"accepted {label:?}");
    }
    let text="Utilisateur : Bonjour.\nAssistant\u{00a0}: Je travaille chez Acme.";
    assert!(bind_speaker_evidence(text,"Je travaille chez Acme.","Utilisateur","").is_err());
    let request=spaced_binding_request(text);
    assert!(bind_native_evidence(&request,"Je travaille chez Acme.","Utilisateur","Acme","Utilisateur").is_err());
}
#[test]
fn recommendation_heading_is_not_a_conversation_turn() {
    let text="assistant: Here are ideas.\nRecommendations:\nTry gardening.";
    assert_eq!(bind_speaker_evidence(text,"gardening","assistant","assistant").unwrap(),"assistant: Here are ideas.\nRecommendations:\nTry gardening");
    let other="assistant: Here are ideas.\nuser: Try gardening.";
    assert!(bind_speaker_evidence(other,"gardening","assistant","assistant").is_err());
}
