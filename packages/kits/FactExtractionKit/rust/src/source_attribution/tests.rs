// codechi:test zit
   /// A colon followed by a combining mark is still the header delimiter,
   /// found by scalar in both ports. Swift twin:
   /// `SourceAttributionProofTests.aColonBeforeACombiningMarkEndsTheHeader`.
   #[test]fn a_colon_before_a_combining_mark_ends_the_header(){
       let source="Alice:\u{301} hello world";
       let digest=super::SourceAttributionProof::digest_source(source);
       let span=crate::FactSourceSpan{start:0,end:source.chars().count(),start_utf8_byte:0,end_utf8_byte:source.len()};
       let proof=super::SourceAttributionProof::create_in_chunk(source,"hello world","Alice",&digest,&span).unwrap();
       assert_eq!((proof.header_span.start_utf8_byte,proof.header_span.end_utf8_byte),(0,6));
       assert_eq!((proof.evidence_span.start_utf8_byte,proof.evidence_span.end_utf8_byte),(9,20));
   }
use super::*;
#[test]fn governing_date_excerpt_preserves_exact_attribution_and_rejects_ambiguous_prefixes(){
 let prefix="前文🙂\n";let excerpt="Date: 2026-08-01\nUtilisateur : J’ai couru hier.";
 let source=format!("{prefix}{excerpt}");let digest=SourceAttributionProof::digest_source(&source);
 let chunk=FactSourceSpan{start:prefix.chars().count(),end:source.chars().count(),start_utf8_byte:prefix.len(),end_utf8_byte:source.len()};
 let proof=SourceAttributionProof::create_in_chunk(excerpt,excerpt,"Utilisateur",&digest,&chunk).unwrap();
 assert_eq!(proof.evidence_span,chunk);assert_eq!(proof.header_span.start_utf8_byte,prefix.len()+"Date: 2026-08-01\n".len());
 assert!(proof.validates_source(&source,"Utilisateur",excerpt));
 for bad in ["prose\nuser: I ran yesterday.","Date: yesterday\nuser: I ran yesterday.",
  "Date: 2026-08-01\nDate: 2026-08-02\nuser: I ran yesterday.",
  "Date: 2026-08-01\nuser: one\nassistant: two", "Date: 2026-08-01\nuser:",
  "Date: 2026-08-01\nuser: one\nuser: two"] {
  let span=FactSourceSpan{start:0,end:bad.chars().count(),start_utf8_byte:0,end_utf8_byte:bad.len()};
  assert!(SourceAttributionProof::create_in_chunk(bad,bad,"user",&SourceAttributionProof::digest_source(bad),&span).is_none(),"{bad}");
 }
 let wrong=SourceAttributionProof::create_in_chunk(excerpt,excerpt,"assistant",&digest,&chunk);assert!(wrong.is_none());
 let mut forged=proof.clone();forged.header_span.start+=1;assert!(!forged.validates_source(&source,"Utilisateur",excerpt));
}
#[test]fn short_quote_has_independent_literal_attribution(){
 let source=format!("assistant: {}\nConsider stretching daily.","context ".repeat(200));let digest=format!("{:x}",Sha256::digest(source.as_bytes()));
 let span=FactSourceSpan{start:0,end:source.chars().count(),start_utf8_byte:0,end_utf8_byte:source.len()};
 let proof=SourceAttributionProof::create_in_chunk(&source,"Consider stretching daily.","assistant",&digest,&span).unwrap();
 assert!(proof.validates_source(&source,"assistant","Consider stretching daily."));
 for field in 0..4{let mut forged=proof.clone();match field{0=>forged.source_digest="0".repeat(64),1=>forged.speaker="user".into(),2=>forged.header_span.end_utf8_byte+=1,_=>forged.evidence_span.start+=1};assert!(!forged.validates_source(&source,"assistant","Consider stretching daily."));}
 let changed=source.replace("\nConsider","\nuser: Consider");assert!(!proof.validates_source(&changed,"assistant","Consider stretching daily."));
 assert!(SourceAttributionProof::create_in_chunk("assistant: first\nuser: Consider stretching daily.","Consider stretching daily.","assistant",&digest,&span).is_none());
}

#[test]fn spaced_speaker_colon_preserves_exact_scalar_and_byte_proof(){
 for spacing in ["", " ", "\u{00a0}", " \u{00a0}"] {
  let prefix="Préface 日本語\n";
  let header=format!("Utilisateur{spacing}:");
  let quote="Je travaille maintenant chez Acme comme comptable.";
  let source=format!("{prefix}{header} {quote}");
  let digest=SourceAttributionProof::digest_source(&source);
  let span=FactSourceSpan{start:37,end:37+source.chars().count(),start_utf8_byte:71,end_utf8_byte:71+source.len()};
  let proof=SourceAttributionProof::create_in_chunk(&source,quote,"Utilisateur",&digest,&span).unwrap();
  assert_eq!(proof.header_span,FactSourceSpan{
   start:37+prefix.chars().count(),end:37+prefix.chars().count()+header.chars().count(),
   start_utf8_byte:71+prefix.len(),end_utf8_byte:71+prefix.len()+header.len()});
  assert_eq!(proof.evidence_span,FactSourceSpan{
   start:37+prefix.chars().count()+header.chars().count()+1,end:37+source.chars().count(),
   start_utf8_byte:71+prefix.len()+header.len()+1,end_utf8_byte:71+source.len()});
  assert!(proof.validates_chunk(&source,"Utilisateur",quote,&digest,&span));
  let restored:SourceAttributionProof=serde_json::from_slice(&serde_json::to_vec(&proof).unwrap()).unwrap();
  assert!(restored.validates_chunk(&source,"Utilisateur",quote,&digest,&span));
  let mut forged=proof.clone();forged.header_span.end_utf8_byte-=1;
  assert!(!forged.validates_chunk(&source,"Utilisateur",quote,&digest,&span));
  let full_span=FactSourceSpan{start:0,end:source.chars().count(),start_utf8_byte:0,end_utf8_byte:source.len()};
  let full=SourceAttributionProof::create_in_chunk(&source,quote,"Utilisateur",&digest,&full_span).unwrap();
  assert!(full.validates_source(&source,"Utilisateur",quote));
  assert!(SourceAttributionProof::create_in_chunk(&source,quote,"Assistant",&digest,&span).is_none());
 }
}
#[test]fn spaced_headers_do_not_turn_metadata_or_quoted_labels_into_speakers(){
 let quote="Je travaille chez Acme.";
 for label in ["Date ","Date\u{00a0}","Context ","Attribution ","Utilisateur\t"," Utilisateur ",
   "> Utilisateur ","\"Utilisateur\" ","2024-10-01 ","This has five separate words "] {
  let source=format!("{label}: {quote}");let digest=SourceAttributionProof::digest_source(&source);
  let span=FactSourceSpan{start:0,end:source.chars().count(),start_utf8_byte:0,end_utf8_byte:source.len()};
  assert!(headers(&source).is_empty(),"accepted nonheader {label:?}");
  assert!(SourceAttributionProof::create_in_chunk(&source,quote,label.trim(),&digest,&span).is_none());
 }
 for source in [format!("Utilisateur : first\nAssistant\u{00a0}: {quote}"),
   format!("Utilisateur : {quote}\nUtilisateur : {quote}")] {
  let digest=SourceAttributionProof::digest_source(&source);
  let span=FactSourceSpan{start:0,end:source.chars().count(),start_utf8_byte:0,end_utf8_byte:source.len()};
  assert!(SourceAttributionProof::create_in_chunk(&source,quote,"Utilisateur",&digest,&span).is_none());
 }
 let source="Utilisateur : first\nAssistant\u{00a0}: second";
 let digest=SourceAttributionProof::digest_source(source);
 let span=FactSourceSpan{start:0,end:source.chars().count(),start_utf8_byte:0,end_utf8_byte:source.len()};
 assert!(SourceAttributionProof::create_in_chunk(source,"first\nAssistant\u{00a0}: second","Utilisateur",&digest,&span).is_none());
}
