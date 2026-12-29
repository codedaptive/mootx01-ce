//! `Location`: the `--location` value of install and uninstall.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Location {
    Global,
    Local,
}
