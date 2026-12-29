// codechi:test zit
use sqlcipher::{VendoredEngineVersion, VendoredEngineVersionError};

#[path = "vendored_engine_version/support.rs"]
mod support;
use support::{missing, not_an_i32, version, AMALGAMATION, C, H, HEADER};

#[test]
fn from_sources_reads_the_engine_versions_from_the_define_lines() {
    let rows: Vec<(&str, &str, &str, Result<VendoredEngineVersion, VendoredEngineVersionError>)> = vec![
        ("plain sources", HEADER, AMALGAMATION, version("3.54.1", 3054001, "4.21.0 community")),
        (
            "multi-token build value",
            HEADER,
            "#define CIPHER_VERSION_NUMBER 4.21.0\n#define CIPHER_VERSION_BUILD community edition\n",
            version("3.54.1", 3054001, "4.21.0 community edition"),
        ),
        (
            "extra spaces collapse",
            HEADER,
            "#define CIPHER_VERSION_NUMBER 4.21.0\n#define   CIPHER_VERSION_BUILD   community    edition  \n",
            version("3.54.1", 3054001, "4.21.0 community edition"),
        ),
        (
            "missing amalgamation define",
            HEADER,
            "#define CIPHER_VERSION_NUMBER 4.21.0\n",
            missing("CIPHER_VERSION_BUILD", C),
        ),
        (
            "missing header define",
            "#define SQLITE_VERSION \"3.54.1\"\n",
            AMALGAMATION,
            missing("SQLITE_VERSION_NUMBER", H),
        ),
        (
            "number with a suffix",
            "#define SQLITE_VERSION \"3.54.1\"\n#define SQLITE_VERSION_NUMBER 3054001x\n",
            AMALGAMATION,
            not_an_i32("3054001x"),
        ),
        (
            "number past i32",
            "#define SQLITE_VERSION \"3.54.1\"\n#define SQLITE_VERSION_NUMBER 99999999999\n",
            AMALGAMATION,
            not_an_i32("99999999999"),
        ),
        (
            "first match wins",
            "#define SQLITE_VERSION \"3.54.1\"\n#define SQLITE_VERSION \"3.0.0\"\n#define SQLITE_VERSION_NUMBER 3054001\n",
            AMALGAMATION,
            version("3.54.1", 3054001, "4.21.0 community"),
        ),
        (
            "valueless and indented lines skipped",
            "#define SQLITE_VERSION\n  #define SQLITE_VERSION \"9\"\n#define SQLITE_VERSION \"3.54.1\"\n#define SQLITE_VERSION_NUMBER 3054001\n",
            AMALGAMATION,
            version("3.54.1", 3054001, "4.21.0 community"),
        ),
        (
            "two faults: missing SQLITE_VERSION and a bad number",
            "#define SQLITE_VERSION_NUMBER 3054001x\n",
            AMALGAMATION,
            not_an_i32("3054001x"),
        ),
        (
            "two faults: missing SQLITE_VERSION and missing CIPHER_VERSION_BUILD",
            "#define SQLITE_VERSION_NUMBER 3054001\n",
            "#define CIPHER_VERSION_NUMBER 4.21.0\n",
            missing("CIPHER_VERSION_BUILD", C),
        ),
    ];
    let failures: Vec<String> = rows
        .into_iter()
        .filter_map(|(row, header, amalgamation, expected)| {
            let got = VendoredEngineVersion::from_sources(header, H, amalgamation, C);
            (got != expected).then(|| format!("{row}: expected {expected:?}, got {got:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
