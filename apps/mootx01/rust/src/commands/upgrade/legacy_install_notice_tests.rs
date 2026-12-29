// codechi:test zit
use super::legacy_install_notice;
use super::super::legacy_install_dir;
use crate::test_support::ScratchDir;

#[test]
fn legacy_install_notice_cases() {
    let cases: [(&str, bool, bool, &[&str], Option<u8>); 5] = [
        ("none still running", true, false, &[], Some(0)),
        ("mgr still running", true, false, &["mootx01-mgr"], Some(1)),
        ("two still running", true, false, &["mootx01", "mootx01-mgr"], Some(2)),
        ("absent", false, false, &[], None),
        ("same folder", true, true, &[], None),
    ];
    for (name, exe_present, same, still_running, expected) in cases {
        let local_app_data = ScratchDir::new("legacy-notice");
        let legacy = legacy_install_dir(&local_app_data);
        assert_eq!(legacy, local_app_data.join("Programs").join("mootx01"), "{name}");
        std::fs::create_dir_all(&legacy).unwrap();
        if exe_present { std::fs::write(local_app_data.join("Programs").join("mootx01").join("mootx01.exe"), b"exe").unwrap(); }
        let bin = if same { legacy.clone() } else { local_app_data.join(".mootx01").join("bin") };
        let programs = local_app_data.join("Programs");
        let share = programs.join("share");
        let lib = programs.join("lib");
        let expected = expected.map(|case| match case {
            0 => format!("An earlier install remains in {}, {} and {}; mootx01 now runs from {}, and those folders can be removed.", legacy.display(), share.display(), lib.display(), bin.display()),
            1 => format!("An earlier install remains in {} and {}; mootx01 now runs from {}, and those folders can be removed; keep {}: task mootx01-mgr still runs from it.", share.display(), lib.display(), bin.display(), legacy.display()),
            _ => format!("An earlier install remains in {} and {}; mootx01 now runs from {}, and those folders can be removed; keep {}: tasks mootx01 and mootx01-mgr still run from it.", share.display(), lib.display(), bin.display(), legacy.display()),
        });
        assert_eq!(legacy_install_notice(&legacy, &bin, still_running), expected, "{name}");
    }
}
