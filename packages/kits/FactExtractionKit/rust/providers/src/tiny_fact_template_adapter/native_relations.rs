use std::collections::BTreeSet;

use super::native_phrases::native_phrases;
use super::native_source_lines::NativeSourceLine;
use super::native_text::{native_assertion_match, native_name, native_safe_body, native_statements};

/// A descriptor repair must not choose between two people's dates. Count
/// explicit birthday clauses, excluding hypothetical/question/quotation scopes.
pub(super) fn native_birthday_claim_count(lines:&[NativeSourceLine<'_>],value:&str)->usize {
    let value=value.to_lowercase();
    lines.iter().filter(|line|!line.scoped && native_safe_body(line.body))
        .flat_map(|line|native_statements(line.body)).map(|clause| {
            let clause=clause.to_lowercase();let mut positions=BTreeSet::new();
            for join in native_phrases("birthday_on").0 {
                let join=join.trim_start_matches("'s").trim_start_matches("’s");
                for (offset,_) in clause.match_indices(&format!("{join}{value}")) {positions.insert(offset+join.len());}
            }
            positions.len()
        }).sum()
}

/// Alternate explicit grammatical forms still require the model's complete
/// proposed value verbatim. This is grounding, never a source-only extractor.
pub(super) fn native_additional_relation(clause:&str,subject:&str,predicate:&str,value:&str,speaker:Option<&str>)->bool {
    let direct=|join:&str|native_assertion_match(clause,&format!("{subject}{join}{value}"));
    match predicate {
        "anniversary_on"=>["'s wedding anniversary is ","’s wedding anniversary is "].iter().any(|join|direct(join)),
        "married_on"=>clause.strip_prefix(&format!("{subject} married ")).and_then(|rest|rest.split_once(" on "))
            .is_some_and(|(partner,date)|native_name(partner) && date==value),
        "has_skill"=>direct(" knows ") || direct(" know "),
        "partner_of"=>["partner","spouse","husband","wife"].iter().any(|relation|
            native_assertion_match(clause,&format!("{value} is {subject}'s {relation}"))
                || native_assertion_match(clause,&format!("{subject}'s {relation} is {value}"))),
        "related_to"=>["brother","sister","mother","father","son","daughter","cousin","parent","child","grandmother","grandfather"].iter().any(|relation|
            native_assertion_match(clause,&format!("{subject}'s {relation} is {value}"))
                || native_assertion_match(clause,&format!("{value} is {subject}'s {relation}"))),
        "has_qualification"=>native_assertion_match(clause,&format!("{subject} has a {value} degree"))
            || (value.ends_with(" degree") && direct(" has a ")) ,
        "regularly_does"=>["every ","daily","weekly","monthly","regularly","each "].iter().any(|marker|value.contains(marker)) && direct(" "),
        "has_appointment"=>value.contains("appointment") && (direct(" has a ") || direct(" have a ")),
        "has_goal"=>direct("'s goal is to ") || direct("’s goal is to ") || direct(" aims to "),
        "achieved"=>(["completed ","finished ","won ","earned "].iter().any(|verb|value.starts_with(verb)) && direct(" "))
            || [" completed "," completed her "," completed his "," completed their "," finished "," won "," earned "].iter().any(|join|direct(join)),
        "instructed"=>speaker==Some("assistant") && subject=="assistant" && clause==value.trim_end_matches(['.','!'])
            && ["save ","keep ","use ","make ","check ","run ","open ","close ","copy ","delete ","write ","read ","do ","avoid ","remember "]
                .iter().any(|verb|value.to_lowercase().starts_with(verb)),
        "other_fact"=>direct("'s ") || direct("’s "),
        _=>false,
    }
}
