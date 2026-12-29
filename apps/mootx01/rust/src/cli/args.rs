//! `Args`: the peekable argv iterator every subcommand parser reads.

pub(super) type Args<'a> = std::iter::Peekable<std::slice::Iter<'a, String>>;
