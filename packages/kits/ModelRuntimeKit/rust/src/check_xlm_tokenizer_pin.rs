use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::Value;
use std::path::Path;

const SPECIALS: [(&str, i64); 5] = [("<s>", 0), ("<pad>", 1), ("</s>", 2), ("<unk>", 3), ("<mask>", 250001)];

struct Asset<'a> {
    model_type: &'a str,
    unk_id: i64,
    vocab: Vec<(&'a str, f64)>,
    byte_fallback: bool,
    normalizer_type: &'a str,
    charsmap: &'a str,
}

pub fn check_xlm_tokenizer_pin(tokenizer_path: &Path) -> Result<(), String> {
    let data = std::fs::read(tokenizer_path).map_err(|e| format!("Cannot read tokenizer asset: {e}"))?;
    let json: Value = serde_json::from_slice(&data).map_err(|e| format!("Cannot parse tokenizer asset: {e}"))?;
    let asset = decode_asset(&json).ok_or("Tokenizer asset does not decode as the XLM-R asset")?;
    let charsmap = Some(&asset)
        .filter(|a| a.model_type == "Unigram" && a.unk_id == 3 && a.vocab.len() == 250002 && !a.byte_fallback)
        .filter(|a| a.normalizer_type == "Precompiled")
        .and_then(|a| STANDARD.decode(a.charsmap).ok())
        .ok_or("Expected the XLM-R 250002 Unigram/precompiled asset")?;
    if !pre_tokenization_pinned(&json) {
        return Err("Unsupported pre-tokenization, truncation or padding".into());
    }
    let added = pinned_added_tokens(&json).ok_or("Unsupported added tokens or post-processor")?;
    for (piece, id) in SPECIALS {
        let token = added.iter().find(|token| str_at(Some(token), "content") == Some(piece));
        if !token.is_some_and(|token| added_token_pinned(token, id)) {
            return Err(format!("Unsupported added-token behavior for {piece}"));
        }
    }
    for (piece, id) in SPECIALS {
        if usize::try_from(id).ok().and_then(|i| asset.vocab.get(i)).map(|entry| entry.0) != Some(piece) {
            return Err(format!("Unexpected special token {piece}"));
        }
    }
    check_charsmap(&charsmap)?;
    if asset.vocab.iter().any(|(piece, score)| !score.is_finite() || piece.is_empty()) {
        return Err("Invalid Unigram vocabulary".into());
    }
    Ok(())
}

fn decode_asset(json: &Value) -> Option<Asset<'_>> {
    let model = json.get("model").filter(|m| m.is_object())?;
    let normalizer = json.get("normalizer").filter(|n| n.is_object())?;
    let vocab = model.get("vocab")?.as_array()?.iter().map(|entry| {
        let fields = entry.as_array()?;
        Some((fields.first()?.as_str()?, fields.get(1)?.as_f64()?))
    }).collect::<Option<Vec<_>>>()?;
    Some(Asset {
        model_type: str_at(Some(model), "type")?,
        unk_id: integer(model.get("unk_id")?)?,
        vocab,
        byte_fallback: model.get("byte_fallback")?.as_bool()?,
        normalizer_type: str_at(Some(normalizer), "type")?,
        charsmap: str_at(Some(normalizer), "precompiled_charsmap")?,
    })
}

fn pre_tokenization_pinned(json: &Value) -> bool {
    let pre = json.get("pre_tokenizer");
    let Some([split, meta]) = objects(pre.and_then(|p| p.get("pretokenizers"))).map(Vec::as_slice) else {
        return false;
    };
    str_at(pre, "type") == Some("Sequence")
        && str_at(Some(split), "type") == Some("WhitespaceSplit")
        && str_at(Some(meta), "type") == Some("Metaspace")
        && str_at(Some(meta), "replacement") == Some("▁")
        && str_at(Some(meta), "prepend_scheme") == Some("always")
        && meta.get("add_prefix_space").map_or(true, |v| bridged_bool(v) == Some(true))
        && json.get("truncation").is_some_and(Value::is_null)
        && json.get("padding").is_some_and(Value::is_null)
}

fn pinned_added_tokens(json: &Value) -> Option<&Vec<Value>> {
    let added = objects(json.get("added_tokens")).filter(|a| a.len() == SPECIALS.len())?;
    let post = json.get("post_processor");
    let [first, sequence, last] = objects(post.and_then(|p| p.get("single")))?.as_slice() else { return None };
    let pinned = str_at(post, "type") == Some("TemplateProcessing")
        && str_at(first.get("SpecialToken"), "id") == Some("<s>")
        && str_at(sequence.get("Sequence"), "id") == Some("A")
        && str_at(last.get("SpecialToken"), "id") == Some("</s>");
    pinned.then_some(added)
}

fn added_token_pinned(token: &Value, id: i64) -> bool {
    let flag = |key: &str| token.get(key).and_then(bridged_bool);
    token.get("id").and_then(bridged_integer) == Some(id)
        && flag("single_word") == Some(false)
        && flag("normalized") == Some(false)
        && flag("special") == Some(true)
        && flag("lstrip") == Some(id == 250001)
        && flag("rstrip") == Some(false)
}

fn check_charsmap(bytes: &[u8]) -> Result<(), String> {
    let Some(&head) = bytes.first_chunk::<4>().filter(|_| bytes.len() >= 8) else {
        return Err("Truncated charsmap".into());
    };
    let trie_bytes = usize::try_from(u32::from_le_bytes(head)).unwrap_or(usize::MAX);
    if trie_bytes < 4 || trie_bytes % 4 != 0 || trie_bytes > bytes.len() - 5 {
        return Err("Invalid charsmap trie length".into());
    }
    let strings = &bytes[4 + trie_bytes..];
    if strings.last() != Some(&0) || std::str::from_utf8(strings).is_err() {
        return Err("Invalid charsmap replacement text".into());
    }
    Ok(())
}

fn str_at<'a>(value: Option<&'a Value>, key: &str) -> Option<&'a str> {
    value?.get(key)?.as_str()
}

fn objects(value: Option<&Value>) -> Option<&Vec<Value>> {
    value?.as_array().filter(|items| items.iter().all(Value::is_object))
}

fn integer(value: &Value) -> Option<i64> {
    value.as_i64().or_else(|| {
        value.as_f64().filter(|f| f.fract() == 0.0 && *f >= -9.223_372_036_854_775_808e18 && *f < 9.223_372_036_854_775_808e18)
            .map(|f| f as i64)
    })
}

fn bridged_integer(value: &Value) -> Option<i64> {
    value.as_bool().map(i64::from).or_else(|| integer(value))
}

fn bridged_bool(value: &Value) -> Option<bool> {
    value.as_bool().or_else(|| match value.as_f64()? {
        f if f == 0.0 => Some(false),
        f if f == 1.0 => Some(true),
        _ => None,
    })
}
