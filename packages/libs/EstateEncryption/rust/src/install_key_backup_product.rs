#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InstallKeyBackupProduct<'a> {
    pub folder_name: &'a str,
    pub registry_segment: &'a str,
}
