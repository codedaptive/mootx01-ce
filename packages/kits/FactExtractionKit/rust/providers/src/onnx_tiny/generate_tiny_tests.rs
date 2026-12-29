use super::{generate_tiny, DecoderExit, FactExtractionError, TinySteps};
use tokenizers::{models::wordlevel::WordLevel, pre_tokenizers::whitespace::WhitespaceSplit, Tokenizer};

struct ScriptedSteps {
    tokenizer: Tokenizer,
    cache: Vec<u32>,
    occupied: usize,
    first: usize,
}

impl TinySteps for ScriptedSteps {
    fn capacity(&self) -> usize { 16 }
    fn prefill_tokens(&self) -> usize { 4 }
    fn cached(&self) -> &[u32] { &self.cache }
    fn tokenizer(&self) -> &Tokenizer { &self.tokenizer }
    fn stop_tokens(&self) -> &[u32] { &[7] }
    fn maximum_new_tokens(&self) -> usize { 3 }

    fn prefill(&mut self, prompt: &[u32]) -> Result<Vec<f32>, FactExtractionError> {
        self.cache.resize(self.occupied, 0);
        self.cache.extend_from_slice(prompt);
        let mut logits = vec![0.0; 8];
        logits[self.first] = 1.0;
        Ok(logits)
    }

    fn step(&mut self, token: u32, _: usize) -> Result<Vec<f32>, FactExtractionError> {
        self.cache.push(token);
        let mut logits = vec![0.0; 8];
        logits[if token == 1 { 2 } else { 3 }] = 1.0;
        Ok(logits)
    }
}

#[test]
fn generate_tiny_exit_cases() {
    let vocabulary = [("[UNK]", 0), ("caféx", 1), ("ab", 2), ("xyz", 3), ("p", 4)]
        .into_iter().map(|(word, id)| (word.to_string(), id)).collect();
    let model = WordLevel::builder().vocab(vocabulary).unk_token("[UNK]".into()).build().unwrap();
    let mut tokenizer = Tokenizer::new(model);
    tokenizer.with_pre_tokenizer(Some(WhitespaceSplit));
    let cases = [
        (7, 0, "output ended without a complete JSON object: exit stop token 7, 0 tokens generated, 0 scalars decoded"),
        (1, 0, "output ended without a complete JSON object: exit maximum new tokens, 3 tokens generated, 12 scalars decoded"),
        (1, 14, "output ended without a complete JSON object: exit cache capacity, 1 tokens generated, 5 scalars decoded"),
    ];
    for (index, (first, occupied, expected)) in cases.into_iter().enumerate() {
        let mut steps = ScriptedSteps { tokenizer: tokenizer.clone(), cache: Vec::new(), occupied, first };
        let Err(FactExtractionError::NeedsSubdivision(reason)) = generate_tiny(&mut steps, "p", None, None) else {
            panic!("expected subdivision in case {index}");
        };
        assert_eq!(reason, expected, "case {index}");
    }
}

#[test]
fn decoder_exit_refusal_cases() {
    let cases = [
        (DecoderExit::StopToken(7), 0, 0, "output ended without a complete JSON object: exit stop token 7, 0 tokens generated, 0 scalars decoded"),
        (DecoderExit::CacheCapacity, 1, 5, "output ended without a complete JSON object: exit cache capacity, 1 tokens generated, 5 scalars decoded"),
        (DecoderExit::MaximumNewTokens, 3, 12, "output ended without a complete JSON object: exit maximum new tokens, 3 tokens generated, 12 scalars decoded"),
    ];
    for (exit, generated, scalars, expected) in cases {
        assert_eq!(exit.refusal(generated, scalars), expected, "{exit:?}");
    }
}
