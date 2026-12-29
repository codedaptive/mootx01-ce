use persistence_kit::EstateEncryptionConfig;

use super::EstateManifestEncryption;

#[test]
fn for_config_gives_the_manifest_word_of_each_mode() {
    let cases = [
        ("off", EstateEncryptionConfig::off(), EstateManifestEncryption::Off),
        ("plaintext", EstateEncryptionConfig::plaintext(), EstateManifestEncryption::Plaintext),
        ("row encryption", EstateEncryptionConfig::row_encryption(), EstateManifestEncryption::Encrypted),
        ("full database", EstateEncryptionConfig::full_database(), EstateManifestEncryption::Encrypted),
        ("full database with key", EstateEncryptionConfig::full_database_with_key(vec![7; 32]), EstateManifestEncryption::Encrypted),
    ];
    for (name, config, word) in cases {
        assert_eq!(EstateManifestEncryption::for_config(&config), word, "{name}");
    }
}
