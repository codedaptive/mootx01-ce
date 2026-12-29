// codechi:test zut
use std::path::Path;
use model_runtime_kit::{ModelAsset,RuntimeFailure};
use super::receipt_charge;
use crate::test_scratch::ScratchDir;

#[test]
fn receipt_charge_charges_the_measured_peak_or_the_installed_bytes() {
    let scratch=ScratchDir::new("receipt-charge");
    std::fs::create_dir_all(scratch.path()).unwrap();
    let write=|text:&'static [u8]|move |path:&Path|std::fs::write(path,text).unwrap();
    let rows:Vec<(&str,Box<dyn Fn(&Path)>,Result<(i64,i64,Option<i64>),RuntimeFailure>,bool)>=vec![
        ("absent",Box::new(|_:&Path|{}),Ok((1024,1024,None)),false),
        ("lab_only",Box::new(write(br#"{"schema_version":1,"lab_only":true}"#)),Ok((1060,1060,None)),true),
        ("other schema",Box::new(write(br#"{"schema_version":2,"measured_peak_bytes":300000000}"#)),Ok((1076,1076,None)),true),
        ("not json",Box::new(write(b"not json")),Ok((1032,1032,None)),true),
        ("valid",Box::new(write(br#"{"schema_version":1,"measured_peak_bytes":300000000}"#)),Ok((1076,300_000_000,None)),true),
        ("peak below installed",Box::new(write(br#"{"schema_version":1,"measured_peak_bytes":1}"#)),Ok((1068,1068,Some(1))),true),
        ("peak past the budget",Box::new(write(br#"{"schema_version":1,"measured_peak_bytes":4611686018427387904}"#)),Err(RuntimeFailure::ResourceDenied),true),
        ("oversized",Box::new(|path:&Path|std::fs::write(path,vec![b' ';64*1024+1]).unwrap()),Err(RuntimeFailure::UnsupportedPackage),true),
        #[cfg(unix)]
        ("dangling symlink",Box::new(|path:&Path|std::os::unix::fs::symlink(path.with_file_name("absent.json"),path).unwrap()),Err(RuntimeFailure::UnsupportedPackage),true),
        #[cfg(unix)]
        ("plain file/under it",Box::new(|path:&Path|std::fs::write(path.parent().unwrap(),b"plain").unwrap()),Ok((1024,1024,None)),false),
        #[cfg(unix)]
        ("directory",Box::new(|path:&Path|std::fs::create_dir(path).unwrap()),Err(RuntimeFailure::UnsupportedPackage),true),
        #[cfg(unix)]
        ("unreadable",Box::new(|path:&Path|{
            std::fs::write(path,br#"{"schema_version":1,"measured_peak_bytes":300000000}"#).unwrap();
            std::fs::set_permissions(path,std::os::unix::fs::PermissionsExt::from_mode(0o000)).unwrap();
        }),Ok((1024,1024,None)),false),
    ];
    for (label,place,expected,joins) in rows {
        let receipt=scratch.join(format!("{}.export-receipt.json",label.replace(' ',"-")));
        place(&receipt);
        if label=="unreadable"&&std::fs::File::open(&receipt).is_ok() {
            eprintln!("receipt_charge: row unreadable skipped: a mode 000 receipt opens for this user");
            continue;
        }
        let mut assets=vec![ModelAsset::new("model.onnx","/fixture/model.onnx","0".repeat(64),1000),
            ModelAsset::new("tokenizer.json","/fixture/tokenizer.json","0".repeat(64),24)];
        assert_eq!(receipt_charge(&mut assets,Some(&receipt)),expected,"{label}");
        if expected.is_ok() {
            assert_eq!(assets.iter().any(|a|a.name=="export-receipt.json"),joins,"{label}: receipt asset");
        }
    }
    let mut assets=vec![ModelAsset::new("model.onnx","/fixture/model.onnx","0".repeat(64),1000),
        ModelAsset::new("tokenizer.json","/fixture/tokenizer.json","0".repeat(64),24)];
    assert_eq!(receipt_charge(&mut assets,Some(Path::new("relative.export-receipt.json"))),Ok((1024,1024,None)),"relative path");
}
