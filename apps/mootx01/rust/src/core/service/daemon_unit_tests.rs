// codechi:test zit
use super::*;

#[test]
fn daemon_unit_shape() {
    let u = daemon_unit("/home/u/.mootx01/bin/mootx01", true);
    assert!(u.contains("ExecStart=/home/u/.mootx01/bin/mootx01 serve --http auto"));
    assert!(u.contains("Restart=on-failure"));
    assert!(u.contains("WantedBy=default.target"));
    // Inherit systemd's journal stdout and inherited stderr defaults.
    assert!(!u.contains("StandardOutput="));
    assert!(!u.contains("StandardError="));
    // Nothing about the estate travels in the unit: the catalog names it.
    assert!(!u.contains("MOOTX01_DATA_DIR"));
    // vault-on baked explicitly
    assert!(u.contains("Environment=MOOTX01_VAULT=1"));
    // The encoder pace is set, never implied: the install-time core count.
    assert!(u.contains(&format!("Environment=MOOTX01_ENCODE_THREADS={}\n", install_encode_threads())));
    assert!(install_encode_threads() >= 1);
}

#[test]
fn daemon_unit_vault_off() {
    let u = daemon_unit("/b", false);
    assert!(u.contains("Environment=MOOTX01_VAULT=0"));
    assert!(!u.contains("MOOTX01_VAULT=1"));
}
