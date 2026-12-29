use super::check_scope_flags::check_scope_flags;

/// Source-only contradiction guards preserve the scope of a complete Tiny claim.
pub(crate) fn check_evidence_scope(evidence:&str,subject:&str,value:&str,status:&str)->Result<(),String> {
    // Split explicit contrastive negatives, not ordinary lists: negation in
    // "I do not like tea, coffee" must still cover coffee.
    let scoped=evidence.replace(", not ", "\nnot ");
    // Sentence splitting removes delimiters, so a full-sentence value must
    // use the same delimiter-free form to find its own claim.
    let clause_value=value.trim_end().trim_end_matches(['.','!','?','。','！','？']);
    let clauses=scoped.split(['.','!','?','。','！','？','\n'])
        .filter(|clause|!clause_value.is_empty()&&clause.contains(clause_value)).collect::<Vec<_>>();
    let relevant=if clauses.is_empty(){evidence.to_owned()}else{clauses.join(" ")};
    let without_values=relevant.replace(value,"").replace(subject,"").to_lowercase().replace("n’t"," not").replace("n't"," not");
    check_scope_flags(evidence, &without_values, status, None)
}
