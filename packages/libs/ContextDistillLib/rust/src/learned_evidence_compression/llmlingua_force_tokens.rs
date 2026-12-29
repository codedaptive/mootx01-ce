//! `llmlingua_force_tokens`: exact surface forms for the protected reference recipe.

/// Exact surface forms for the protected reference recipe, first-occurrence ordered.
/// Tokenizer providers must perform the 100-token alias substitution before inference.
pub fn llmlingua_force_tokens(source:&str)->Result<Vec<String>,String> {
    let mut concepts=vec!["not","no","never","neither","nor","without","cannot","can't","don't","doesn't","didn't","isn't","aren't","wasn't","weren't","won't","wouldn't","shouldn't","couldn't","hasn't","haven't","hadn't","may","might","can","could","would","should","must","need","required","perhaps","probably","possibly","maybe","likely","unlikely","seem","seems","seemed","apparently","hope","hopes","hoped","usually","sometimes","often","rarely","unless","except","only","if","otherwise","however","approximately","about","almost","at least","at most","more than","less than","up to","before","after","until","since","according to","prefer","preferred","prefers","+","−","<",">","≤","≥","="];
    concepts.sort_by_key(|value|std::cmp::Reverse(value.chars().count()));
    let chars=source.chars().collect::<Vec<_>>();
    let word=|c:char|c.is_alphanumeric() || c=='_';
    let normalize=|c:char| if c=='’' {'\''} else {c.to_lowercase().next().unwrap_or(c)};
    let mut forms=vec!["\n".into(),"?".into()]; let mut start=0;
    while start<chars.len() {
        if start>0 && word(chars[start-1]) {start+=1;continue;}
        let found=concepts.iter().find_map(|concept| {
            let needle=concept.chars().collect::<Vec<_>>(); let end=start+needle.len();
            (end<=chars.len() && (end==chars.len() || !word(chars[end]))
                && chars[start..end].iter().copied().map(normalize).eq(needle)).then_some(end)
        });
        if let Some(end)=found {
            let form=chars[start..end].iter().collect::<String>();
            if !forms.contains(&form) {forms.push(form);}
            start=end;
        } else {start+=1;}
    }
    if forms.len()>100 {Err("protection exceeds 100 aliases".into())} else {Ok(forms)}
}
