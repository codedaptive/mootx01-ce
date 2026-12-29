use super::*;

/// A password reader: receives the prompt, returns the line entered.
/// Production passes `unlock_authority::read_password_line` (the controlling
/// terminal, echo off, never stdin); tests inject scripted answers so they
/// never touch a terminal.
pub(super) type PasswordReader<'a> = &'a mut dyn FnMut(&str) -> io::Result<String>;
