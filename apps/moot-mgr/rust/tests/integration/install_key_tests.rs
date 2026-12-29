// install_key_tests.rs — the resident host's install key custody.
//
// The host's install-key start rules are published in MOOT_MGR_SPEC §12, Start order.
// Rule labels below also state their constraints inline; K-2, K-3 and K-4
// refer to docs/reference/ESTATEENCRYPTION_SPEC.md §8.1.
//   R-12: an absent key file is restored from a good backup, not assigned a newly generated key.
//   R-31: `db create` and `upgrade` load first and create only when nothing exists.
//   R-36: moot-mgr creates the first key for its own estates.
//   R-78: a first install key is minted only into an estates directory with no encrypted estate.
//   K-2: nothing at the key path (file, link, directory or other) is ever deleted, replaced or followed.
//   K-3: a link, directory or other non-regular entry at the key path is a loud `installKeyPathOccupied`, whatever the backup holds.
//   K-4: loading never creates a first key; the host explicitly calls create only after an unrecoverable load with nothing at the key path.
//
// `ResidentHost::start` LOADS the estates-directory install key first. moot-mgr owns its
// `<config>/moot-mgr/estates` directory, so under an encrypted posture its start makes that
// create call when the load is `InstallKeyUnrecoverable` AND nothing sits at the key path
// (load first, then create): a fresh home gets a key and serves. A memberwise config reads
// the encrypted posture, and the real binary reads the default estate's setting, which a
// fresh home does not have, so every test here is under an encrypted posture. The start
// under a plaintext posture loads only and creates no key; that is covered in
// new_estate_posture_tests.rs. The create refuses a directory that holds an encrypted
// estate, so the start fails with the create's own text, which names the key path, the backup
// record and the estate, and writes nothing. Every other load failure stops the start with its
// fix-it text. A link or other entry at the key path is never followed, replaced or deleted.
// A backup record already in the way, which the create refuses, stops the start with the
// load's fix-it text.
//
// Memberwise tests name a backup folder inside their scratch directory. The tests
// that run the real binary give each a fresh HOME, so its backup lands in that
// HOME and nothing is written to the developer's own home.

// The tests, by the start they drive; their shared setup, the real binary's process
// wrapper included (support/serve_child.rs, Unix only), is support.rs.
mod backup_record;
mod encrypted_estates;
mod first_start;
#[cfg(unix)]
mod real_binary;
mod support;
mod unusable_key;
