/// Generate the capture hook script content for the current platform.
///
/// - `binary_path`: absolute path to the installed `mootx01` binary (e.g.
///   `~/.mootx01/bin/mootx01`). The script executes this path directly rather
///   than relying on `mootx01` being on `PATH`, so the hook works even when the
///   shell PATH inside the hook env differs from the user's interactive PATH.
#[cfg(not(target_os = "windows"))]
pub fn hook_script_content(binary_path: &str) -> String {
    format!(
        "#!/usr/bin/env sh\n\
         # capture-harness-memory.sh\n\
         # Installed by `mootx01 enable harness-memory`. Do not edit manually.\n\
         # Remove with: `mootx01 disable harness-memory`\n\
         exec \"{binary_path}\" hook-capture\n"
    )
}

#[cfg(target_os = "windows")]
pub fn hook_script_content(binary_path: &str) -> String {
    format!(
        "@echo off\r\n\
         :: capture-harness-memory.bat\r\n\
         :: Installed by `mootx01 enable harness-memory`. Do not edit manually.\r\n\
         :: Remove with: `mootx01 disable harness-memory`\r\n\
         \"{binary_path}\" hook-capture\r\n"
    )
}
