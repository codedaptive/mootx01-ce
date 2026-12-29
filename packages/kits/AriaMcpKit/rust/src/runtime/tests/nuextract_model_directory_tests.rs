// codechi:test zit
use crate::process_model_runtime::native_package_fixtures::{write_tiny_package, PEAK};
use crate::test_scratch::ScratchDir;

#[test]
fn nuextract_resolves_the_installed_share_from_the_bundle_and_the_cli() {
    let home = ScratchDir::new("nuextract-share");
    let bin = home.join(".mootx01/bin");
    let contents = bin.join("Mootx01DaemonProvider.app/Contents");
    let write = |path: &std::path::Path| {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, b"x").unwrap();
    };
    let cli = bin.join("mootx01");
    let bundle_exe = contents.join("MacOS/Mootx01DaemonProvider");
    write(&cli);
    write(&bundle_exe);
    let settings = home.join("config");

    write_tiny_package(&contents.join("share/mootx01/models/nuextract-tiny-v1.5"), PEAK);
    assert_eq!(crate::runtime::nuextract_model_directory(&settings, Some(&bundle_exe)), None);

    let installed = home.join(".mootx01/share/mootx01/models/nuextract-tiny-v1.5");
    write_tiny_package(&installed, PEAK);
    std::fs::remove_file(installed.join("decode_b.onnx.data")).unwrap();
    assert_eq!(crate::runtime::nuextract_model_directory(&settings, Some(&bundle_exe)), None);

    write_tiny_package(&installed, PEAK);
    let expected = Some(installed.canonicalize().unwrap());
    assert_eq!(crate::runtime::nuextract_model_directory(&settings, Some(&bundle_exe)), expected);
    assert_eq!(crate::runtime::nuextract_model_directory(&settings, Some(&cli)), expected);
}
