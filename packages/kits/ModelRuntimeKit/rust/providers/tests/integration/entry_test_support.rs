use std::path::Path;

pub const ONNX: &str = "/models/llmlingua/model.onnx";

pub fn write_entry(dir: &Path, named: &str, partition: Option<&str>) {
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(dir.join("model.txt"), named).unwrap();
    if let Some(partition) = partition {
        std::fs::create_dir_all(dir.join(partition)).unwrap();
        std::fs::write(dir.join(partition).join("model"), "").unwrap();
    }
}

pub fn regular_file(cache: &Path) {
    std::fs::create_dir_all(cache.parent().unwrap()).unwrap();
    std::fs::write(cache, "").unwrap();
}
