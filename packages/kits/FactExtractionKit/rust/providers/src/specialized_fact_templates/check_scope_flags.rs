pub(super) fn check_scope_flags(evidence: &str, without_values: &str, status: &str, retained_claim: Option<&str>) -> Result<(), String> {
    // Correlative "not only ... but also" affirms both values. This narrow
    // idiom is not a negative assertion; ordinary "not" remains a guard.
    let without_values=without_values.replace("not only", "");
    let words=without_values.split(|c:char|!c.is_alphabetic()).filter(|s|!s.is_empty()).collect::<Vec<_>>();
    let negated=words.iter().any(|w|["not","never","no","nunca","jamás","pas","jamais","aucun","aucune","nicht","kein","keine","keinen"].contains(w));
    if matches!(status,"asserted"|"quoted") && negated {return Err("evidence_polarity_conflict".into());}
    if matches!(status,"negated"|"quoted-negated") && !negated {return Err("evidence_polarity_unresolved".into());}
    // Copying a quotation or hypothetical sentence does not make it factual.
    // Internal negation belongs to a retained generic proposition, but these
    // assertion-scope markers remain relevant even inside the copied value.
    let claim_words = retained_claim.unwrap_or("").to_lowercase();
    let scope_words = words.iter().copied().chain(claim_words.split(|ch: char| !ch.is_alphabetic()).filter(|word| !word.is_empty())).collect::<Vec<_>>();
    let quoted=scope_words.iter().any(|w|["said","says","claimed","reported","dit","disait","dijo","afirmó","sagte","behauptete"].contains(w))
        && evidence.contains(['"','“','”','«','»','„']);
    if quoted && matches!(status,"asserted"|"negated") {return Err("evidence_quotation_scope_conflict".into());}
    let hypothetical=scope_words.iter().any(|w|["hypothetical","hypothetically","pretend","imagine","imagina","imaginons","hypothétique","hypothetisch","angenommen"].contains(w));
    if hypothetical && matches!(status,"asserted"|"negated") {return Err("evidence_hypothetical_scope_conflict".into());}
    Ok(())
}
