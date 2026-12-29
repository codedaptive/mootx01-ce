use std::path::Path;

use super::powershell::powershell;
use super::ps_quote::ps_quote;
use super::user_path_kind::user_path_kind;
use super::user_path_with::user_path_with;

#[cfg(target_os = "windows")]
pub fn repoint_user_path(old_entries: &[&str], new_dir: &Path) -> Result<bool, String> {
    let existing_kind = powershell(r"$k = Get-Item 'HKCU:\Environment'; if ($k.GetValueNames() -contains 'Path') { $k.GetValueKind('Path') } else { '' }")?;
    let kind = user_path_kind(&existing_kind)?;
    let current = powershell(r"(Get-Item 'HKCU:\Environment').GetValue('Path', '', 'DoNotExpandEnvironmentNames')")?;
    let repointed = user_path_with(&current, old_entries, new_dir);
    if repointed == current { return Ok(false); }
    powershell(&format!(
        r"[Microsoft.Win32.Registry]::SetValue('HKEY_CURRENT_USER\Environment', 'Path', {}, [Microsoft.Win32.RegistryValueKind]::{})",
        ps_quote(&repointed),
        kind
    ))?;
    powershell("[Environment]::SetEnvironmentVariable('MOOTX01_PATH_CHANGED', '1', 'User')")?;
    powershell("[Environment]::SetEnvironmentVariable('MOOTX01_PATH_CHANGED', $null, 'User')")?;
    Ok(true)
}
