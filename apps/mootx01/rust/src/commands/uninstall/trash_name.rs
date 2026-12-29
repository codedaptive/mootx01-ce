/// Human name of the platform trash destination, for prompts and reports.
pub(crate) fn trash_name() -> &'static str {
    #[cfg(target_os = "macos")]
    {
        "the macOS Trash"
    }
    #[cfg(target_os = "windows")]
    {
        "the Recycle Bin"
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        "the system trash"
    }
}
