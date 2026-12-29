use serde_json::{json, Value};

/// The `[CLS]`, `[SEP]` and `[PAD]` ids of a tokenizer file of the accepted
/// shape (`CrossEncoderTokenizer::load`), or `None`.
pub(super) fn checked_shape(file: &Value) -> Option<(u32, u32, u32)> {
    let normalizer = json!({"type": "Sequence", "normalizers": [
        {"type": "Replace", "pattern": {"Regex": "\\s{2,}|[\\n\\r\\t]"}, "content": " "},
        {"type": "NFC"},
        {"type": "Strip", "strip_left": false, "strip_right": true}]});
    let metaspace = json!({"type": "Metaspace", "replacement": "\u{2581}", "prepend_scheme": "always", "split": true});
    let pre_tokenizer = &file["pre_tokenizer"];
    if !is_unigram(&file["model"]) || file["normalizer"] != normalizer
        || (*pre_tokenizer != metaspace && *pre_tokenizer != json!({"type": "Sequence", "pretokenizers": [metaspace]})) {
        return None;
    }
    let (cls, sep) = pair_template(&file["post_processor"])?;
    let added = file["added_tokens"].as_array().filter(|tokens| added_tokens_are_plain_specials(tokens))?;
    let pad = added.iter().find(|t| t["content"] == "[PAD]")?["id"].as_u64()?;
    Some((cls, sep, u32::try_from(pad).ok()?))
}

/// A Unigram model without byte fallback, its vocab `[piece, score]` pairs and
/// its `unk_id` an index into them.
fn is_unigram(model: &Value) -> bool {
    let Some(vocab) = model["vocab"].as_array() else { return false };
    model["type"] == "Unigram" && model["byte_fallback"] == false
        && model["unk_id"].as_u64().is_some_and(|unk| unk < vocab.len() as u64)
        && vocab.iter().all(|e| matches!(e.as_array().map(Vec::as_slice),
            Some([p, s]) if p.as_str().is_some_and(|p| !p.is_empty()) && s.as_f64().is_some_and(f64::is_finite)))
}

/// Every added token split out of the raw text as the lab's are: special,
/// not normalized, and with no `lstrip`, `rstrip` or `single_word`; a
/// non-empty content and an id in 0..=i32::MAX, no id or content used twice.
/// Read from the file itself, since the crate keeps one of a repeated id or
/// content silently (Swift: `CrossEncoderTokenizer.addedTokens`).
fn added_tokens_are_plain_specials(tokens: &[Value]) -> bool {
    let mut ids = std::collections::BTreeSet::new();
    let mut contents = std::collections::BTreeSet::new();
    tokens.iter().all(|t| t["special"] == true && t["normalized"] == false
        && t["lstrip"] == false && t["rstrip"] == false && t["single_word"] == false
        && t["content"].as_str().is_some_and(|c| !c.is_empty() && contents.insert(c))
        && t["id"].as_u64().is_some_and(|id| id <= i32::MAX as u64 && ids.insert(id)))
}

/// A `TemplateProcessing` whose `pair` is `[CLS] A [SEP] B [SEP]`: the
/// `[CLS]` and `[SEP]` ids, each the one id its `special_tokens` entry holds,
/// in 0..=i32::MAX (Swift: `singleID`).
fn pair_template(post: &Value) -> Option<(u32, u32)> {
    let pair: Vec<(&str, &str)> = post["pair"].as_array()?.iter()
        .map(|piece| piece.as_object().and_then(|o| o.iter().next()).map(|(kind, v)| (kind.as_str(), v["id"].as_str().unwrap_or_default())))
        .collect::<Option<_>>()?;
    let template = [("SpecialToken", "[CLS]"), ("Sequence", "A"), ("SpecialToken", "[SEP]"), ("Sequence", "B"), ("SpecialToken", "[SEP]")];
    if post["type"] != "TemplateProcessing" || pair != template {
        return None;
    }
    let special = |name: &str| -> Option<u32> {
        match post["special_tokens"][name]["ids"].as_array()?.as_slice() {
            [id] => u32::try_from(id.as_u64()?).ok().filter(|&id| id <= i32::MAX as u32),
            _ => None,
        }
    };
    Some((special("[CLS]")?, special("[SEP]")?))
}
