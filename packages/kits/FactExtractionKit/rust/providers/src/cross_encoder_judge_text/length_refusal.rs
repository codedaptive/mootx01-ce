/// The refusal for a claim of `tokens` tokens, the pair's three specials
/// included, when it leaves no premise token in `max_tokens` (`ce_case`'s
/// `over_limit`: `>=`), or `None` when a premise token fits. A refused claim
/// fails the source as `InferenceFailed` before any chunk is scored.
pub fn length_refusal(tokens: usize, max_tokens: usize) -> Option<String> {
    (tokens >= max_tokens).then(|| format!(
        "cross-encoder judge: claim is {tokens} tokens with the pair's specials, leaving no premise token in the package's max_tokens {max_tokens}"))
}
