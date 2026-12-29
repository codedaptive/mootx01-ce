//! write_mootai_fixture.rs — the stand-in `mootai` the install tests launch.

use std::os::unix::fs::PermissionsExt;

/// Writes `<dir>/mootai`, mode 0o755: a script that appends `$0\t$1\t$$` per
/// launch to `<dir>/mootai.launches` and exits 0, which
/// `assert_installed_sibling_child` reads.
pub fn write_mootai_fixture(dir: &std::path::Path) {
    let mootai = dir.join("mootai");
    std::fs::write(&mootai, "#!/bin/sh\nprintf '%s\\t%s\\t%s\\n' \"$0\" \"$1\" \"$$\" >> \"$0.launches\"\nexit 0\n").unwrap();
    std::fs::set_permissions(&mootai, std::fs::Permissions::from_mode(0o755)).unwrap();
}
