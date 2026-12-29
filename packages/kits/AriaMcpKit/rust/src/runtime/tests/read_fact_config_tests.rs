// codechi:test rit
use crate::runtime::*;
use crate::test_scratch::ScratchDir;

#[test]
fn a_config_that_repeats_a_key_is_refused() {
    let dir = ScratchDir::new("fact-repeat");
    std::fs::create_dir_all(dir.path()).unwrap();
    let config = dir.join("config.json");
    // serde_json would read judge on and bins here, Foundation judge off and curves.
    std::fs::write(&config, br#"{"fact_extraction":{"judge":"off","judge":"on","threshold_mode":"curves","threshold_mode":"bins"}}"#).unwrap();
    assert_eq!(read_fact_config(dir.path()), Err("fact extraction configuration repeats a key"));
    assert_eq!(fact_chain_status_lines(dir.path(), &FactChainPreferences::default()), ["Fact threshold mode: unavailable (fact extraction configuration repeats a key)",
        "Fact judge: unavailable (fact extraction configuration repeats a key)",
        "Fact quality levels: unavailable (fact extraction configuration repeats a key)"]);
    // A repeat anywhere in the file, and text that does not parse, which is refused as such.
    std::fs::write(&config, br#"{"fact_extraction":{},"fact_extraction":{"judge":"on"}}"#).unwrap();
    assert_eq!(read_fact_config(dir.path()), Err("fact extraction configuration repeats a key"));
    std::fs::write(&config, br#"{"fact_extraction":"#).unwrap();
    assert_eq!(read_fact_config(dir.path()), Err("fact extraction configuration must be an object"));
    // Text Foundation reads and serde_json does not (UTF-16, a byte-order mark, a trailing comma), and
    // nesting past the shared limit, are refused alike.
    let utf16: Vec<u8> = r#"{"fact_extraction":{"judge":"on"}}"#.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let nested = format!("{}{}", "[".repeat(fact_extraction_kit::JSON_MAXIMUM_NESTING + 1), "]".repeat(fact_extraction_kit::JSON_MAXIMUM_NESTING + 1));
    let deep_ok = format!(r#"{{"x":{}{}}}"#, "[".repeat(fact_extraction_kit::JSON_MAXIMUM_NESTING - 1), "]".repeat(fact_extraction_kit::JSON_MAXIMUM_NESTING - 1));
    for bad in [utf16, vec![0xEF, 0xBB, 0xBF, b'{', b'}'], br#"{"fact_extraction":{"judge":"on",}}"#.to_vec(),
                br#"{"a":[1,]}"#.to_vec(), nested.into_bytes()] {
        std::fs::write(&config, &bad).unwrap();
        assert_eq!(read_fact_config(dir.path()), Err("fact extraction configuration must be an object"));
    }
    // A comma or bracket inside a string is text, and nesting at the limit reads.
    std::fs::write(&config, br#"{"fact_extraction":{"note":",}]"}}"#).unwrap();
    assert!(read_fact_config(dir.path()).unwrap().is_some());
    std::fs::write(&config, deep_ok.as_bytes()).unwrap();
    assert!(read_fact_config(dir.path()).unwrap().is_some());
    // A config.json that cannot be read (here a directory) is unreadable, in both ports.
    std::fs::remove_file(&config).unwrap();
    std::fs::create_dir_all(&config).unwrap();
    assert_eq!(fact_chain_status_lines(dir.path(), &FactChainPreferences::default()), ["Fact threshold mode: unavailable (fact extraction configuration is unreadable)",
        "Fact judge: unavailable (fact extraction configuration is unreadable)",
        "Fact quality levels: unavailable (fact extraction configuration is unreadable)"]);
    std::fs::remove_dir_all(&config).unwrap();
    assert_eq!(read_fact_config(dir.path()), Ok(None));
}
