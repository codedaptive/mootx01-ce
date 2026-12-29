// codechi:test zut
use std::path::Path;

use super::community_layout_dir_under;

#[test]
fn layout_is_under_the_given_configuration_directory() {
    assert_eq!(
        community_layout_dir_under(Path::new("/fixed/config")),
        Path::new("/fixed/config/community-daemon")
    );
}
