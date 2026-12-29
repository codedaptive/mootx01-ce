/// `checker_text.pack_chunks`: whole sentences packed greedily, a chunk
/// closing when the next sentence would take it past `size` counted tokens,
/// joined with `" "`. A sentence over `size` is a chunk of its own; no
/// sentences give one empty chunk. As in Python, a chunk holding only
/// zero-token `"\n"` items is not empty: it still closes before a sentence
/// that would take it past `size`.
pub fn pack_chunks(sentences: &[String], size: usize, count: impl Fn(&str) -> usize) -> Vec<String> {
    let empty = [String::new()];
    let sentences = if sentences.is_empty() { &empty[..] } else { sentences };
    let mut chunks = Vec::new();
    let mut current: Vec<&str> = Vec::new();
    let mut tokens = 0;
    for sentence in sentences {
        let k = count(sentence);
        if !current.is_empty() && tokens + k > size {
            chunks.push(current.join(" "));
            current.clear();
            tokens = 0;
        }
        current.push(sentence);
        tokens += k;
    }
    chunks.push(current.join(" "));
    chunks
}
