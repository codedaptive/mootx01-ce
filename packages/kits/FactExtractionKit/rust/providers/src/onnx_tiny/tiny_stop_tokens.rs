use tokenizers::Tokenizer;

const STOP_TOKENS: [&str; 3] = ["<|endoftext|>", "<|end|>", "<|im_end|>"];

pub(super) fn tiny_stop_tokens(tokenizer: &Tokenizer) -> Vec<u32> {
    STOP_TOKENS.iter().filter_map(|token| tokenizer.token_to_id(token)).collect()
}
