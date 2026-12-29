//! `mootx01 serve --mount` skips an estate already served, and decides every mount's posture before the first open.
//! Integration group: each test runs the real binary as a child process on real estates and real SQLite files,
//! and reads its stderr. Unix only: the aliases are symbolic and hard links.
#![cfg(unix)]

// Links the SQLCipher engine that `rusqlite` needs, as the other integration targets do.
extern crate sqlcipher;

mod held_database;
mod posture_order;
mod support;
