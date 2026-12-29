use std::{env, fs};
use serde_json::{json, Value};
use uuid::Uuid;
use model_runtime_kit::validation_support::write_validation_receipt_to;

#[test]
fn explicit_path_ignores_environment_and_refuses_package_paths() {
    const KEY: &str = "MOOT_LORA_RECEIPT_PATH";
    let receipt = json!({"port": "rust", "assets": [{"path": "base.onnx"}]});
    for (relative, override_env, allowed) in [
        ("receipt.json", false, true),
        ("explicit.json", true, true),
        ("package/x.json", false, false),
        ("package/sub/x.json", false, false),
    ] {
        let root = env::temp_dir().join(Uuid::new_v4().to_string());
        fs::create_dir(&root).unwrap();
        let package = root.join("package");
        fs::create_dir_all(package.join("sub")).unwrap();
        let path = root.join(relative);
        let other = root.join("env.json");
        let original = env::var_os(KEY);
        if override_env { env::set_var(KEY, &other); }
        let result = write_validation_receipt_to(&receipt, &path, &package);
        if override_env {
            match original {
                Some(value) => env::set_var(KEY, value),
                None => env::remove_var(KEY),
            }
        }
        assert!(!other.exists(), "{relative}");
        if allowed {
            assert_eq!(result.unwrap(), path);
            assert_eq!(serde_json::from_slice::<Value>(&fs::read(&path).unwrap()).unwrap(), receipt);
        } else {
            assert_eq!(result.unwrap_err(), "the receipt must stay outside the package");
            assert!(!path.exists(), "{relative}");
        }
        fs::remove_dir_all(root).unwrap();
    }
}
