// codechi:test rit
use super::*;
use crate::test_support::ScratchDir;

#[test]
fn upgrade_placements_by_archive_shape() {
    struct Row {
        label: &'static str,
        archive_files: &'static [&'static str],
        new_binary: &'static str,
        exe_suffix: &'static str,
        beside_exe: &'static [&'static str],
        expected_names: &'static [&'static str],
    }
    let rows = [
        Row {
            label: "windows",
            archive_files: &["mootx01.exe", "mootai.exe", "DirectML.dll", "lib/onnxruntime.dll"],
            new_binary: "mootx01.exe",
            exe_suffix: ".exe",
            beside_exe: &["DirectML.dll"],
            expected_names: &["mootx01.exe", "mootai.exe", "DirectML.dll"],
        },
        Row {
            label: "unix with mootai",
            archive_files: &["mootx01", "mootai"],
            new_binary: "mootx01",
            exe_suffix: "",
            beside_exe: &[],
            expected_names: &["mootx01", "mootai"],
        },
        Row {
            label: "unix without mootai",
            archive_files: &["mootx01"],
            new_binary: "mootx01",
            exe_suffix: "",
            beside_exe: &[],
            expected_names: &["mootx01"],
        },
    ];
    for row in rows {
        let scratch = ScratchDir::new("mootx01-placements");
        let archive = scratch.join("archive");
        let bin_dir = scratch.join("home/.mootx01/bin");
        for file in row.archive_files {
            let path = archive.join(file);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, file.as_bytes()).unwrap();
        }
        let placements =
            upgrade_placements(&archive.join(row.new_binary), &bin_dir, row.exe_suffix, row.beside_exe);
        let expected: Vec<(PathBuf, PathBuf)> = row
            .expected_names
            .iter()
            .map(|name| (archive.join(name), bin_dir.join(name)))
            .collect();
        assert_eq!(placements, expected, "{}", row.label);
        assert!(
            placements.iter().all(|(_, target)| target.parent() == Some(bin_dir.as_path())),
            "{}: every target sits directly in bin_dir",
            row.label
        );
    }
}
