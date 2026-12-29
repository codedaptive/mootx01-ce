/// Match __chunk_context's inclusive endpoint exactly. A 511-content-token
/// chunk fills 512 model positions with BOS and drops only EOS. If decoding
/// and retokenizing changes content IDs, inference fails instead of dropping
/// source text or inventing source coordinates.
pub(super) fn token_windows(tokens:&[String],aliases:&std::collections::HashMap<String,String>)->Vec<std::ops::Range<usize>> {
    let mut output=Vec::new();let mut start=0;
    while start<tokens.len() {
        if start+510>tokens.len()-1 {output.push(start..tokens.len());break;}
        let mut end=start+510;
        for index in (start+1..=end).rev() {
            let token=aliases.get(&tokens[index]).unwrap_or(&tokens[index]);
            if [".","\n"].contains(&token.as_str()) {end=index;break;}
        }
        output.push(start..end+1);start=end+1;
    }
    output
}
