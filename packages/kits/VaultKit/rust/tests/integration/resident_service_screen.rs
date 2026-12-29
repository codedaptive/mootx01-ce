use vault_kit::{test_seams::{MemoryVault, ResidentServiceSeams}, BlockedVaultImport};

use super::resident_support::{ResidentFixture, NOW};

fn assert_rejected(marker: &str, changed: bool) {
    let vault = MemoryVault::new();
    vault.put("public.md", "# Public gate control\nOrdinary public content.");
    let protected = format!("---\n{marker}\n---\n# Protected gate content\nMust not cross the resident inbound gate.");
    if !changed {
        vault.put("protected.md", &protected);
    }
    let fixture = ResidentFixture::new(&vault);
    fixture.service.start().unwrap();
    if changed {
        vault.put("protected.md", &protected);
        fixture.service.check_vault_now();
    }
    fixture.service.stop();
    assert_eq!(fixture.service.blocked_imports(), vec![BlockedVaultImport::new("protected.md".into(), NOW)]);
    assert_eq!(fixture.contents("public"), vec!["# Public gate control\nOrdinary public content."]);
    assert_eq!(fixture.contents("protected"), Vec::<String>::new());
}

#[test]
fn resident_rejects_private_marked_note() {
    assert_rejected("exportability: private", false);
}

#[test]
fn resident_rejects_restricted_marked_note() {
    assert_rejected("sensitivity: restricted", false);
}

#[test]
fn resident_rejects_secret_marked_note() {
    assert_rejected("sensitivity: secret", false);
}

#[test]
fn resident_rejects_marked_note_on_vault_change() {
    assert_rejected("sensitivity: restricted", true);
}

#[test]
fn resident_rejects_unrecognised_sensitivity_label() {
    for marker in ["sensitivity: Secret", "sensitivity: RESTRICTED", "sensitivity: 'secret'", "sensitivity: secret # keep out", "sensitivity: [secret]"] {
        assert_rejected(marker, false);
    }
}

#[test]
fn resident_rejects_unrecognised_exportability_label() {
    for marker in ["exportability: Private", "exportability: PUBLIC"] {
        assert_rejected(marker, false);
    }
}

#[test]
fn resident_rejects_mis_cased_label_key() {
    for marker in ["Sensitivity: secret", "EXPORTABILITY: private", "Sensitivity: normal", "sensitivity: normal\nSensitivity: secret"] {
        assert_rejected(marker, false);
    }
}

#[test]
fn resident_rejects_whitespace_only_sensitivity_label() {
    assert_rejected("sensitivity: \"  \"", false);
}

#[test]
fn resident_imports_public_note_unchanged() {
    let vault = MemoryVault::new();
    vault.put("public.md", "# Public unchanged\nOrdinary unmarked note.");
    let fixture = ResidentFixture::new(&vault);
    fixture.service.start().unwrap();
    fixture.service.stop();
    assert_eq!(fixture.contents("public"), vec!["# Public unchanged\nOrdinary unmarked note."]);
}

#[test]
fn resident_imports_exact_lowercase_normal_sensitivity_label() {
    let vault = MemoryVault::new();
    vault.put("normal.md", "---\nsensitivity: normal\n---\n# Gate control normal\nOrdinary content.");
    let fixture = ResidentFixture::new(&vault);
    fixture.service.start().unwrap();
    fixture.service.stop();
    assert_eq!(fixture.contents("normal"), vec!["# Gate control normal\nOrdinary content."]);
}

#[test]
fn resident_clock_stamps_blocked_import() {
    let vault = MemoryVault::new();
    vault.put("rejected.md", "---\nexportability: private\n---\n# Rejected");
    let fixture = ResidentFixture::new(&vault);
    fixture.service.start().unwrap();
    fixture.service.stop();
    assert_eq!(fixture.service.blocked_imports(), vec![BlockedVaultImport::new("rejected.md".into(), NOW)]);
}
