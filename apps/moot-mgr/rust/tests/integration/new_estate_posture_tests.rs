// new_estate_posture_tests.rs — the encryption posture of a NEW admin SQLite estate, and
// the custody of the estates directory's one key (BUG-9; R-298 amends S-209).
//
// The rules under test:
//   P  A new SQLite estate takes the DEFAULT estate's encryption setting, read at each
//      create and at host start. The default estate is the catalog record NAMED `default`,
//      not the active record (S-222); a catalog with no such record gives encrypted.
//      Only a readable `plaintext` manifest gives plaintext.
//      Every other outcome (no catalog, an empty catalog, no manifest, an unreadable or
//      refused manifest) gives encrypted. The key's presence never decides it (R-32).
//   K  The estates directory has one key, `<estates-dir>/db.key`, obtained through
//      PersistenceKit. Encrypted posture obtains it and creates it when nothing is there.
//   Order: resolve the posture, then obtain or check the key, and only then create the
//      directory and the file. A refusal never creates the estate file or its manifest.
//      The key step's custody writes (the key file and the backup record) are made by
//      EstateEncryption and are not atomic: a failed or raced write while creating a key,
//      recreating one from its backup, or backing one up can leave a key file (partial or
//      complete) in place, and the next start or create reports its state with the
//      library's fix-it (MOOT_MGR_SPEC §16). These gates drive no failed or raced custody
//      write, so every refusal they drive leaves no directory, no .sqlite, no key and no
//      backup record behind.
//   Existing files: a create or a start never opens, rewrites or re-keys an existing
//      `<uuid>.sqlite` (S-172 part 2).
//   InMemory estates never read the posture and never touch the custody.
//
// Gate map (gates a to g; P is the posture rule read directly):
//   P  direct resolve checks, including the named-default versus active-record fixtures
//   a  encrypted default estate: provisioned ciphertext opens with db.key
//   d  encrypted posture with no obtainable key (a directory at db.key; ciphertext with no
//      key, R-78): EstateKeyUnavailable, nothing written
//   g  host start: plaintext posture loads only; encrypted posture creates the key;
//      plaintext posture with an unreadable key fails loudly and replaces nothing
//
// estate_admin::tests::posture tests the named-default storage cases, gate a's encrypted
// source, gates c and f, and gate e's existing-file preservation through make_storage.
// Those tests open no estate in the coordinator; gate e also starts and stops a host.
//
// Names (R-14): each test carries the snake_case name of its Swift twin in
// NewEstatePostureTests.swift. Parameterised Swift cases carry a case suffix. The S-222
// resolve cases live here; their _provision counterparts live in estate_admin::tests::posture.
// The two gate b refusals over a directory or a dangling link at db.key have no Swift twin:
// Swift custody is a Keychain item, with no key path to occupy.
//
// Each Case points the catalog seam at its scratch directory and holds the serial lock.
// Host worker threads can read the seam's process-wide fallback, so these integration cases
// do not overlap. A test holds one Case at a time because the lock is not reentrant.
// refusal_text_is_pinned only formats errors, so it is a unit test, in
// tests/new_estate_posture_tests.rs.

// The tests, by rule and gate; their shared setup is support.rs.
mod gate_a;
mod gate_b;
mod gate_d;
mod gate_g;
mod install_tree;
mod posture_rule;
pub(crate) mod support;
