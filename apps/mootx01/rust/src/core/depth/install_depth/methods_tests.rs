// codechi:test zit
use super::*;

#[test]
fn mode_flag_parses() {
    assert_eq!(InstallDepth::from_flag("server"), Some(InstallDepth::Server));
    assert_eq!(InstallDepth::from_flag("skills"), Some(InstallDepth::Skills));
    assert_eq!(InstallDepth::from_flag("plugin"), Some(InstallDepth::Plugin));
    assert_eq!(InstallDepth::from_flag("PLUGIN"), Some(InstallDepth::Plugin));
    assert_eq!(InstallDepth::from_flag("bogus"), None);
    assert_eq!(InstallDepth::DEFAULT, InstallDepth::Plugin);
}
