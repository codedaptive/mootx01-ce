use std::path::Path;
use fact_extraction_kit_providers::OnnxTinyPackage;
use super::write_receipt;

pub fn write_tiny_package(dir:&Path,peak:i64) {
    std::fs::create_dir_all(dir).unwrap();
    for name in OnnxTinyPackage::graph_file_names() {
        std::fs::write(dir.join(name),name.as_bytes()).unwrap();
    }
    std::fs::write(dir.join("tokenizer.json"),b"{}").unwrap();
    write_receipt(dir,peak);
}
