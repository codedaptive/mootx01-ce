// codechi:test zit
use super::*;
use crate::onnx_graph::model_naming_weights;

fn selector(outer: &Path, model: Vec<u8>, files: &[&str]) -> std::path::PathBuf {
    let directory = outer.join("selector");
    std::fs::create_dir_all(&directory).unwrap();
    std::fs::write(outer.join("x.weights"), b"w").unwrap();
    std::fs::write(directory.join("model.onnx"), model).unwrap();
    for name in files {
        std::fs::write(directory.join(name), b"w").unwrap();
    }
    directory
}

#[test]
fn selector_model_files_lists_the_model_and_its_files() {
    let outer = tempfile::tempdir().unwrap();
    let receipt = "model.onnx.export-receipt.json";
    type Row<'a> = (&'a str, Vec<u8>, &'a [&'a str], fn(&Path), Result<Vec<&'a str>, RuntimeFailure>);
    let rows: [Row; 6] = [
        ("no external data", vec![], &[receipt], |_| {}, Ok(vec!["model.onnx", "model.onnx.export-receipt.json"])),
        ("weights present", model_naming_weights("w.weights"), &["w.weights", receipt], |_| {},
            Ok(vec!["model.onnx", "w.weights", "model.onnx.export-receipt.json"])),
        ("receipt absent", vec![], &[], |_| {}, Ok(vec!["model.onnx"])),
        ("parent traversal", model_naming_weights("../x.weights"), &[receipt], |_| {}, Err(RuntimeFailure::AssetMismatch)),
        ("undecodable model", vec![0xff], &[receipt], |_| {}, Err(RuntimeFailure::AssetMismatch)),
        ("receipt is a directory", vec![], &[], |dir| {
            std::fs::create_dir(dir.join("model.onnx.export-receipt.json")).unwrap();
        }, Err(RuntimeFailure::UnsupportedPackage)),
    ];
    for (index, (case, model, files, edit, expected)) in rows.into_iter().enumerate() {
        let directory = selector(&outer.path().join(index.to_string()), model, files);
        edit(&directory);
        let expected = expected.map(|names| names.into_iter().map(String::from).collect());
        assert_eq!(selector_model_files(&directory), expected, "{case}");
    }
}

#[cfg(unix)]
#[test]
fn selector_model_files_refuses_a_unix_special_receipt() {
    let outer = tempfile::tempdir().unwrap();
    type Row<'a> = (&'a str, Vec<u8>, &'a [&'a str], fn(&Path), Result<Vec<&'a str>, RuntimeFailure>);
    let rows: [Row; 2] = [
        ("receipt is a fifo", vec![], &[], |dir| {
            let path = std::ffi::CString::new(dir.join("model.onnx.export-receipt.json").into_os_string().into_encoded_bytes()).unwrap();
            assert_eq!(unsafe { libc::mkfifo(path.as_ptr(), 0o644) }, 0);
        }, Err(RuntimeFailure::UnsupportedPackage)),
        ("receipt is a symlink", vec![], &[], |dir| {
            std::os::unix::fs::symlink(dir.join("model.onnx"), dir.join("model.onnx.export-receipt.json")).unwrap();
        }, Err(RuntimeFailure::UnsupportedPackage)),
    ];
    for (index, (case, model, files, edit, expected)) in rows.into_iter().enumerate() {
        let directory = selector(&outer.path().join(index.to_string()), model, files);
        edit(&directory);
        let expected = expected.map(|names| names.into_iter().map(String::from).collect());
        assert_eq!(selector_model_files(&directory), expected, "{case}");
    }
}
