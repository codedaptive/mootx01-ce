//! `EINVAL`: an invalid argument, Linux `renameat2`'s answer for a filesystem
//! without `RENAME_NOREPLACE`. 22 on Darwin and Linux.

pub const EINVAL: i32 = 22;
