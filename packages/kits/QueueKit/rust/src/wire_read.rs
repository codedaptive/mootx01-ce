// Reading a job file's JSON per QUEUEKIT_SPEC § 6 Decode (C-8, C-9), for
// `job::decode_job`.
// Kept over 150 lines only for its inline test module, which reaches the
// module's private items through `super::*`; its items are in `src/wire_read/`.
//
// serde_json alone differs from the wire rule in four ways this module closes:
// - It takes the LAST of duplicate keys; the wire rule takes the first. Every
//   object read here keeps the first and skips a later duplicate with
//   `IgnoredAny`, which only checks its syntax.
// - It reads every value eagerly; the wire rule checks a value it never decodes
//   (an unknown key, a later duplicate) for syntax only. Top-level and
//   `submitted_at` members are therefore kept as `RawValue` and parsed only
//   when read, so a lone surrogate or a 400-digit integer in an unknown key
//   reads without error.
// - It visits an integer-written `-0` as the Double -0.0; the wire rule reads
//   it as the integer 0. `scan` records where each such `-0` sits and
//   the extensions reader writes integer 0 there (SPEC C-9).
// - Its nesting limit is 128 inside parsed values and none inside skipped
//   ones; the wire rule refuses a file nested deeper than 512 anywhere
//   (`scan`) and a value inside extensions at a coding path longer than 100
//   (`MAX_EXTENSION_PATH`).
// `scan` also refuses an object holding two keys that are equal under
// Unicode NFC but written differently (NFC `é` and NFD `e` + U+0301), in
// every object of the file, read or not: canonically equal keys would be
// merged by one reader and kept apart by another, so the file is refused
// instead (SPEC C-9).
// The shared fixture Tests/QueueKitTests/Fixtures/json_forms.tsv pins all of
// this.

#[cfg(test)]
use serde_json::Value;

mod max_nesting;
mod max_extension_path;
mod member;
mod wire_scan;
mod wire_scan_impl;
mod scan;
mod string_body;
mod decode_key;
mod raw_object;
mod raw_object_impl;
mod deserialize_for_raw_object;
mod read_str;
mod read_int;
mod read_extensions;
mod extensions_from_text;
mod push_members;
mod ext_seed;
mod deserialize_seed_for_ext_seed;
mod visitor_for_ext_seed;

pub(crate) use extensions_from_text::extensions_from_text;
pub(crate) use max_extension_path::MAX_EXTENSION_PATH;
pub(crate) use max_nesting::MAX_NESTING;
pub(crate) use member::Member;
pub(crate) use raw_object::RawObject;
pub(crate) use read_extensions::read_extensions;
pub(crate) use read_int::read_int;
pub(crate) use read_str::read_str;
pub(crate) use scan::scan;
pub(crate) use wire_scan::WireScan;
use decode_key::decode_key;
use ext_seed::ExtSeed;
use push_members::push_members;
use string_body::string_body;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stored_extensions_count_the_path_from_the_object() {
        let nest = |n: usize| format!(r#"{{"k":{}{}}}"#, "[".repeat(n), "]".repeat(n));
        // Stored text: "k" is at path 1, its innermost array at path n.
        assert!(extensions_from_text(&nest(100), 0).is_ok());
        assert!(extensions_from_text(&nest(101), 0).is_err());
        // In a job file the same object sits one level deeper.
        assert!(extensions_from_text(&nest(99), 1).is_ok());
        assert!(extensions_from_text(&nest(100), 1).is_err());
        let first = extensions_from_text(r#"{"k":1,"k":2}"#, 0).unwrap();
        assert_eq!(first["k"], 1);
    }

    #[test]
    fn nesting_skips_brackets_in_strings() {
        assert!(scan(br#"{"a":"[[[[\"[[["}"#, 1, false).is_ok());
        assert!(scan(br#"{"a":[]}"#, 1, false).is_err());
        assert!(scan(br#"{"a":[]}"#, 2, false).is_ok());
    }

    #[test]
    fn scan_records_integer_negative_zeros_read_by_first_wins() {
        let paths = |text: &str| {
            let mut out: Vec<Vec<Member>> = Vec::new();
            scan(text.as_bytes(), MAX_NESTING, true).unwrap()
                .for_each_negative_zero_path(|p| out.push(p.iter().map(|m| (*m).clone()).collect()));
            out
        };
        let k = |s: &str| Member::Key(s.to_string());
        assert_eq!(paths(r#"{"k":-0,"a":[1,-0,-0.0,-0e0],"o":{"\u006b":-0}}"#),
                   vec![vec![k("k")], vec![k("a"), Member::Index(1)], vec![k("o"), k("k")]]);
        // A later duplicate's value is not visited, under an escaped key too.
        assert!(paths(r#"{"k":1,"\u006b":-0,"o":[1],"o":[-0]}"#).is_empty());
        // A string holding "-0" is not a number.
        assert!(paths(r#"{"k":"-0"}"#).is_empty());
    }

    #[test]
    fn scan_refuses_keys_equal_under_nfc() {
        // Raw UTF-8 keys and JSON escapes alike: the keys are compared after
        // unescaping. "\u{e9}" is NFC e-acute, "e\u{301}" its NFD form.
        for text in [
            "{\"\u{e9}\":1,\"e\u{301}\":2}",
            r#"{"\u00e9":1,"e\u0301":2}"#,
            r#"{"o":[{"K":1,"\u212a":2}]}"#,
            r#"{"z":{},"z":{"\uac00":1,"\u1100\u1161":2}}"#,
        ] {
            assert!(scan(text.as_bytes(), MAX_NESTING, false).is_err(), "{text}");
        }
        for text in [
            // Code-point equal: a duplicate, first wins (not refused here).
            "{\"\u{e9}\":1,\"\\u00e9\":2}",
            // Different under NFC.
            "{\"e\":1,\"\u{e9}\":2}",
            // Equal under NFC but in two objects.
            "{\"a\":{\"\u{e9}\":1},\"b\":{\"e\u{301}\":2}}",
            // Two lone-surrogate escapes stand as U+FFFD.
            r#"{"\ud800":1,"\ufffd":2}"#,
        ] {
            assert!(scan(text.as_bytes(), MAX_NESTING, false).is_ok(), "{text}");
        }
    }

    /// A pre-scan over untrusted text keeps no per-number copy of its path or
    /// key: a `-0` array under a long key, and `-0`s at the deepest nesting,
    /// make one path node per member, never one path per number, and the
    /// rewrite resolves each node once.
    #[test]
    fn scan_is_linear_on_negative_zeros_under_a_long_key_and_deep_nesting() {
        // A 4 KB key over 1,000 `-0`s.
        let key = "k".repeat(4 * 1024);
        let zeros = 1_000;
        let wide = format!("{{\"{key}\":[{}]}}", vec!["-0"; zeros].join(","));
        let s = scan(wide.as_bytes(), MAX_NESTING, true).unwrap();
        // The key's node once, one index node per element.
        assert_eq!(s.node_count(), zeros + 1);
        let mut total = 0usize;
        s.for_each_negative_zero_path(|p| total += p.len());
        assert_eq!(total, 2 * zeros);
        // Recording off (the whole-file scan in decode_job): nothing kept.
        assert_eq!(scan(wide.as_bytes(), MAX_NESTING, false).unwrap().node_count(), 0);

        // 511 nested arrays (the extensions object makes 512), each level
        // holding `-0`s: each level's member node is made once per element.
        let depth = 511;
        let per_level = 2;
        let level = vec!["-0"; per_level].join(",");
        let mut deep = String::from("{\"k\":");
        for _ in 0..depth { deep.push('['); deep.push_str(&level); deep.push(','); }
        deep.push_str(&"]".repeat(depth));
        deep.push('}');
        let s = scan(deep.as_bytes(), MAX_NESTING, true).unwrap();
        // Per level: `per_level` index nodes for its own zeros, plus one for
        // the element holding the next level; plus the key's node.
        assert!(s.node_count() <= depth * (per_level + 1) + 1, "{} nodes", s.node_count());
        // The rewrite resolves each node once: the long key once, then one
        // lookup per element, never the key once per `-0`.
        let s = scan(wide.as_bytes(), MAX_NESTING, true).unwrap();
        let mut value: Value = serde_json::from_str(&wide).unwrap();
        assert_eq!(s.rewrite_negative_zeros(&mut value), zeros + 1);
        assert!(value[&key].as_array().unwrap().iter().all(|v| v.is_i64() && v.as_i64() == Some(0)));
    }

    /// The whole extensions read preserves every `-0` as integer zero under
    /// a long key. Linearity is proved structurally by the node-count test
    /// above, `scan_is_linear_on_negative_zeros_under_a_long_key_and_deep_nesting`.
    #[test]
    fn extensions_read_under_a_long_key_reads_every_zero_as_integer() {
        let key = "k".repeat(4 * 1024);
        let ext = extensions_from_text(
            &format!("{{\"{key}\":[{}]}}", vec!["-0"; 1_000].join(",")), 1).unwrap();
        assert_eq!(ext.len(), 1);
        let zeros = ext.values().next().unwrap().as_array().unwrap();
        assert_eq!(zeros.len(), 1_000);
        assert!(zeros.iter().all(|v| v.is_i64() && v.as_i64() == Some(0)));
    }

    /// Nodes are made per member and cleared when the member changes, at
    /// every depth: sibling containers and sibling keys each get their own.
    #[test]
    fn negative_zeros_in_sibling_containers_all_read_as_integer_zero() {
        let ext = extensions_from_text(
            r#"{"a":[{"b":-0},{"c":-0,"c2":-0.0}],"d":{"e":-0,"f":-0,"g":[-0.0,-0]},"h":-0}"#, 1).unwrap();
        let want: Value = serde_json::from_str(
            r#"{"a":[{"b":0},{"c":0,"c2":-0.0}],"d":{"e":0,"f":0,"g":[-0.0,0]},"h":0}"#).unwrap();
        assert_eq!(Value::Object(ext), want);
    }
}
