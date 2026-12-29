/// Match an explicit relation inside a conversational sentence while retaining
/// its exact source line. Subject/value co-occurrence alone is insufficient.
pub(super) fn native_assertion_match(clause:&str,expected:&str)->bool {
    let lower=clause.to_lowercase();let needle=expected.to_lowercase();
    lower.match_indices(&needle).any(|(start,_)| {
        let end=start+needle.len();
        (start==0 || !lower[..start].chars().next_back().is_some_and(char::is_alphanumeric))
            && (end==lower.len() || !lower[end..].chars().next().is_some_and(char::is_alphanumeric))
            && !lower[..start].contains([':','—'])
            && !native_words(&lower[..start]).iter().any(|w|
                ["not","false","said","says","reported","claimed","asked","ask","whether","his","her","their"].contains(&w.as_str())
                    || (w=="my" && !needle.starts_with("my ")))
    })
}

pub(super) fn native_safe_body(body:&str)->bool {
    !body.contains(['"','“','”']) && !native_words(body).iter().any(|w|
        ["false","untrue","rumor","rumour","joke","joking","denied","claimed","reported","alleged","supposedly","fictional","hypothetical","imagine","pretend","suppose"].contains(&w.as_str()))
}

pub(super) fn native_statements(body:&str)->Vec<String> {
    let mut fragments=Vec::new();let mut fragment=String::new();
    for character in body.chars() {
        if ['.','!','?'].contains(&character) {
            if character!='?' {fragments.push(fragment);} fragment=String::new();
        } else {fragment.push(character);}
    }
    fragments.push(fragment);
    fragments.into_iter().filter_map(|text| {
        let mut clause=text.trim();
        if clause.is_empty() || scope_marker(clause) {return None;}
        if let Some((greeting,rest))=clause.split_once(',') {
            if greeting.strip_prefix("Hey ").or_else(||greeting.strip_prefix("Hi ")).is_some_and(native_name) {clause=rest.trim();}
        }
        Some(clause.to_owned())
    }).collect()
}

pub(super) fn native_alias_name(alias:&str)->bool {
    let parts=alias.split(' ').collect::<Vec<_>>();
    !parts.is_empty() && parts.len()<=6 && alias.chars().next().is_some_and(char::is_uppercase)
        && !scope_marker(alias) && !native_words(alias).iter().any(|w|["not","he","she","they","we","you","it","his","her","their","our","your"].contains(&w.as_str()))
        && parts.iter().all(|p|!p.is_empty() && p.chars().all(|c|c.is_alphabetic() || ['-','\'','’'].contains(&c)))
}

pub(super) fn native_words(text:&str)->Vec<String> {text.to_lowercase().split(|c:char|!c.is_alphabetic()).filter(|s|!s.is_empty()).map(str::to_owned).collect()}
pub(super) fn scope_marker(text:&str)->bool {
    native_words(text).iter().any(|w|["if","unless","maybe","perhaps","probably","apparently","reportedly",
        "might","could","would","should","fictional","hypothetical","imagine","pretend","suppose"].contains(&w.as_str()))
}
pub(super) fn native_name(value:&str)->bool {
    !native_words(value).iter().any(|w|["he","she","they","we","you","it","his","her","their","our","your","someone","somebody","anyone","anybody","everyone","everybody","nobody","none"].contains(&w.as_str()))
        && !scope_marker(value) && value.split(' ').all(|p|p.chars().next().is_some_and(char::is_uppercase)
        && p.chars().all(|c|c.is_alphabetic() || ['-','\'','’'].contains(&c)))
}
