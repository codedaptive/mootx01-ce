// codechi:test rit
use crate::test_scratch::ScratchDir;

#[test]
fn the_child_is_configured_from_the_install_and_the_settings() {
    use std::time::Duration;

    let fixture = ScratchDir::new("mootai-configuration");
    std::fs::create_dir_all(fixture.join("bin")).unwrap();
    std::fs::write(fixture.join("config.json"),
        br#"{"mootai":{"idle_seconds":30,"maximum_requests":7}}"#).unwrap();
    let executable = fixture.join("bin/mootx01");
    let settings = moot_product_identity::settings::load(fixture.path());
    let (path, limits) = crate::runtime::mootai_child_configuration(&settings, &executable);
    assert_eq!(path, moot_product_identity::installed_share::mootai_executable(&executable));
    assert_eq!(path, fixture.join("bin").join(if cfg!(windows) { "mootai.exe" } else { "mootai" }));
    assert_eq!(limits.idle(), Duration::from_secs(30));
    assert_eq!(limits.maximum_requests(), 7);

    let missing = ScratchDir::new("mootai-unset");
    let settings = moot_product_identity::settings::load(missing.path());
    let (_, limits) = crate::runtime::mootai_child_configuration(&settings, &executable);
    assert_eq!(limits.idle(), Duration::from_secs(120));
    assert_eq!(limits.maximum_requests(), 256);
}
