/// A span prepared for the P5 grounding rule (the model lab's reference implementation,
/// `shared/labels/labelpipe/p5_ground.py` `value_in_quote`, with the span as the quote):
/// whitespace runs (`char::is_whitespace`, the Unicode White_Space property)
/// collapse to one space, leading and trailing whitespace go, and every char
/// takes its full lower-case mapping (`char::to_lowercase`, so no rule depends
/// on its neighbours). A value grounds when its prepared form occurs here as
/// whole words: the char before the match and the char after it are not word
/// characters, and neither is a glue char (`is_glue`), and the value does not
/// start or end with one. Swift: `GroundingText`.
pub(super) struct GroundingText {
    /// The prepared span, and for each of its chars the source char it came from.
    prepared: Vec<char>,
    origin: Vec<usize>,
    source: Vec<char>,
}
impl GroundingText {
    pub(super) fn new(text: &str) -> Self {
        let source: Vec<char> = text.chars().collect();
        let (prepared, origin) = Self::prepare(&source);
        Self { prepared, origin, source }
    }
    fn prepare(input: &[char]) -> (Vec<char>, Vec<usize>) {
        let mut out = Vec::new();
        let mut origin = Vec::new();
        let mut pending = None;
        for (index, c) in input.iter().enumerate() {
            if c.is_whitespace() {
                if !out.is_empty() {
                    pending = pending.or(Some(index));
                }
                continue;
            }
            if let Some(space) = pending.take() {
                out.push(' ');
                origin.push(space);
            }
            for lower in c.to_lowercase() {
                out.push(lower);
                origin.push(index);
            }
        }
        (out, origin)
    }
    /// A word character is Unicode alphabetic, Unicode numeric, or `_`
    /// (Swift `isAlphabetic || numericType != nil || == "_"`).
    fn is_word(c: char) -> bool {
        c.is_alphanumeric() || c == '_'
    }
    /// A control: general category Cc that is not White_Space
    /// (`char::is_control() && !char::is_whitespace()`, Swift
    /// `generalCategory == .control && !isWhitespace`), or a bidi control
    /// (ALM U+061C, LRM/RLM U+200E-U+200F, the embeddings and overrides
    /// U+202A-U+202E, the isolates U+2066-U+2069). No product stores one in a
    /// fact's evidence: a terminal escape or a bidi override in a quote shows
    /// the reader text other than what was matched. The P5 rule has no such
    /// check; this is product hardening (adversarial cases 8-10).
    pub(super) fn is_control(c: char) -> bool {
        (c.is_control() && !c.is_whitespace())
            || matches!(c, '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
    }
    /// A char that joins its neighbours rather than separating them: a
    /// control (`is_control`), or ZWNJ U+200C / ZWJ U+200D. A match edge beside
    /// one is not a word boundary, so "gathering" does not ground after an
    /// emoji's trailing ZWJ. A joiner inside an emoji away from the match is
    /// not an edge and changes nothing.
    fn is_glue(c: char) -> bool {
        Self::is_control(c) || c == '\u{200C}' || c == '\u{200D}'
    }
    /// The source char range of the first whole-word occurrence of `value`,
    /// or `None` when there is none or `value` is blank.
    pub(super) fn whole_word_range(&self, value: &str) -> Option<std::ops::Range<usize>> {
        let needle = Self::prepare(&value.chars().collect::<Vec<_>>()).0;
        // A value that itself starts or ends with glue is not a whole-word match either.
        if needle.is_empty() || needle.len() > self.prepared.len() || Self::is_glue(needle[0]) || Self::is_glue(needle[needle.len() - 1]) {
            return None;
        }
        (0..=self.prepared.len() - needle.len()).find_map(|start| {
            let end = start + needle.len();
            (self.prepared[start..end] == needle[..]
                && (start == 0 || !(Self::is_word(self.prepared[start - 1]) || Self::is_glue(self.prepared[start - 1])))
                && (end == self.prepared.len() || !(Self::is_word(self.prepared[end]) || Self::is_glue(self.prepared[end]))))
            .then(|| self.origin[start]..self.origin[end - 1] + 1)
        })
    }
    /// The smallest exact source interval covering the whole-word occurrence
    /// of every value, or `None` when one does not occur or the interval is
    /// wider than 600 chars. Evidence is never clipped to fit storage.
    pub(super) fn evidence(&self, values: &[&String]) -> Option<String> {
        let mut low = usize::MAX;
        let mut high = 0;
        for value in values {
            let range = self.whole_word_range(value)?;
            low = low.min(range.start);
            high = high.max(range.end);
        }
        (low != usize::MAX && high - low <= 600).then(|| self.source[low..high].iter().collect())
    }
}
