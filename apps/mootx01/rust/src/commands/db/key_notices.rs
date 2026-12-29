/// The restored-key notice `db create` and `install` write when they recreate a missing
/// `db.key` from an existing backup record. It names no path and prints no key
/// bytes: the estate directory and the key are not needed to say that a backup was
/// used, and the key must never reach a terminal or a log. The text ends in a
/// newline so the notice is one whole line when written with `write!`. Both
/// commands write it to stderr, so it stays apart from the success lines on stdout.
pub(crate) const KEY_RESTORED_NOTICE: &str = "Restored the estate key from an existing key backup.\n";

/// The notice when a wrong-length `db.key` is replaced with its backed-up key.
/// EstateEncryption's repair refuses an unreadable file, leaving it as found
/// (R-237), so that outcome prints no restore notice. This names no path or key
/// bytes and ends in a newline, like `KEY_RESTORED_NOTICE`. Each restore outcome
/// writes exactly one of the two lines, never both.
pub(crate) const KEY_UNUSABLE_NOTICE: &str = "db.key was unusable. It was replaced with the estate key from the key backup.\n";
