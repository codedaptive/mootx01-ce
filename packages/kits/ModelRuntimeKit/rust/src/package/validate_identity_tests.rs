// codechi:test zut
use super::*;

#[test]
fn validate_identity_compares_asset_names_by_utf8_bytes() {
    let rows = [
        ("NFC and NFD spellings are distinct", "\u{e9}.bin", "e\u{301}.bin", Ok(())),
        ("byte-identical names are a duplicate", "\u{e9}.bin", "\u{e9}.bin", Err(RuntimeFailure::UnsupportedPackage)),
    ];
    for (name, first, second, expected) in rows {
        let mut descriptor = ModelPackageDescriptor {
            package_id: "p".into(),
            checkpoint_revision: "r".into(),
            assets: vec![
                ModelAsset::new(first, "/m/1", "c".repeat(64), 1),
                ModelAsset::new(second, "/m/2", "d".repeat(64), 2),
            ],
            tokenizer_hash: "".into(),
            architecture: "arch".into(),
            precision: "fp16".into(),
            backend_abi: "abi".into(),
            adapter_version: "a".into(),
            supported_task_kinds: ["k".into()].into(),
            languages: ["en".into()].into(),
            input_limit: 8,
            output_limit: 0,
            installed_bytes: 3,
            estimated_peak_bytes: 1,
        };
        descriptor.package_id = descriptor.derived_package_id().unwrap();
        assert_eq!(descriptor.validate_identity(), expected, "{name}");
    }
}

#[test]
fn validate_identity_refuses_a_limit_out_of_range() {
    let rows = [
        ("zero input refused", 0, 8, Err(RuntimeFailure::UnsupportedPackage)),
        ("one input accepted", 1, 8, Ok(())),
        ("zero output accepted", 8, 0, Ok(())),
    ];
    for (name, input, output, expected) in rows {
        let mut descriptor = ModelPackageDescriptor {
            package_id: "p".into(),
            checkpoint_revision: "r".into(),
            assets: vec![ModelAsset::new("model.bin", "/m/1", "c".repeat(64), 1)],
            tokenizer_hash: "".into(),
            architecture: "arch".into(),
            precision: "fp16".into(),
            backend_abi: "abi".into(),
            adapter_version: "a".into(),
            supported_task_kinds: ["k".into()].into(),
            languages: ["en".into()].into(),
            input_limit: input,
            output_limit: output,
            installed_bytes: 1,
            estimated_peak_bytes: 1,
        };
        descriptor.package_id = descriptor.derived_package_id().unwrap();
        assert_eq!(descriptor.validate_identity(), expected, "{name}");
    }
}

#[test]
fn validate_identity_refuses_non_ascii_task_kinds_and_languages() {
    let rows = [
        ("non-ASCII task kind refused", vec!["k", "\u{e9}"], vec!["en"], Err(RuntimeFailure::UnsupportedPackage)),
        ("non-ASCII language refused", vec!["k"], vec!["en", "\u{e9}"], Err(RuntimeFailure::UnsupportedPackage)),
        ("merge pair NFC first refused", vec!["\u{e9}", "e\u{301}"], vec!["en"], Err(RuntimeFailure::UnsupportedPackage)),
        ("merge pair NFD first refused", vec!["e\u{301}", "\u{e9}"], vec!["en"], Err(RuntimeFailure::UnsupportedPackage)),
        ("merge pair in languages NFC first refused", vec!["k"], vec!["\u{e9}", "e\u{301}"], Err(RuntimeFailure::UnsupportedPackage)),
        ("merge pair in languages NFD first refused", vec!["k"], vec!["e\u{301}", "\u{e9}"], Err(RuntimeFailure::UnsupportedPackage)),
        ("ASCII accepted", vec!["k", "classify"], vec!["en", "fr"], Ok(())),
    ];
    for (name, kinds, languages, expected) in rows {
        let mut descriptor = ModelPackageDescriptor {
            package_id: "p".into(),
            checkpoint_revision: "r".into(),
            assets: vec![ModelAsset::new("model.bin", "/m/1", "c".repeat(64), 1)],
            tokenizer_hash: "".into(),
            architecture: "arch".into(),
            precision: "fp16".into(),
            backend_abi: "abi".into(),
            adapter_version: "a".into(),
            supported_task_kinds: kinds.into_iter().map(String::from).collect(),
            languages: languages.into_iter().map(String::from).collect(),
            input_limit: 8,
            output_limit: 0,
            installed_bytes: 1,
            estimated_peak_bytes: 1,
        };
        descriptor.package_id = descriptor.derived_package_id().unwrap_or_else(|error| panic!("{name}: {error}"));
        let result = descriptor.validate_identity();
        assert_eq!(result, expected, "{name}");
        if let Err(error) = result {
            assert_eq!(error.to_string(), "unsupportedPackage", "{name}");
        }
    }
}

#[test]
fn decoded_descriptors_refuse_non_ascii_task_kinds_and_languages_at_validate_identity() {
    let rows = [
        ("Kelvin task kind ASCII first", r#"["K","\u212A"]"#, r#"["en"]"#, true, false, true),
        ("Kelvin task kind first", r#"["\u212A","K"]"#, r#"["en"]"#, true, false, true),
        ("Kelvin language ASCII first", r#"["K"]"#, r#"["K","\u212A"]"#, false, true, true),
        ("Kelvin language first", r#"["K"]"#, r#"["\u212A","K"]"#, false, true, true),
        ("Kelvin language across fields", r#"["K"]"#, r#"["\u212A"]"#, false, false, true),
        ("ASCII accepted", r#"["K","classify"]"#, r#"["en","fr"]"#, false, false, false),
    ];
    for (name, kinds, languages, kinds_pair, languages_pair, refused) in rows {
        let json = r#"{"packageID":"p","checkpointRevision":"r","assets":[],"tokenizerHash":"","architecture":"arch","precision":"fp16","backendABI":"abi","adapterVersion":"a","supportedTaskKinds":KINDS,"languages":LANGUAGES,"inputLimit":8,"outputLimit":0,"installedBytes":0,"estimatedPeakBytes":1}"#
            .replace("KINDS", kinds).replace("LANGUAGES", languages);
        let mut descriptor: ModelPackageDescriptor = serde_json::from_str(&json)
            .unwrap_or_else(|error| panic!("{name}: decode failed: {error}"));
        if kinds_pair {
            assert_eq!(descriptor.supported_task_kinds, ["K".into(), "\u{212A}".into()].into(), "{name}");
        }
        if languages_pair {
            assert_eq!(descriptor.languages, ["K".into(), "\u{212A}".into()].into(), "{name}");
        }
        descriptor.package_id = descriptor.derived_package_id().unwrap_or_else(|error| panic!("{name}: {error}"));
        let result = descriptor.validate_identity();
        if refused {
            assert_eq!(result, Err(RuntimeFailure::UnsupportedPackage), "{name}");
            assert_eq!(result.unwrap_err().to_string(), "unsupportedPackage", "{name}");
        } else {
            assert_eq!(result, Ok(()), "{name}");
        }
    }
}
