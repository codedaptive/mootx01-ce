use std::path::Path;

pub type TrashPath = Box<dyn Fn(&Path) -> Result<(), String> + Send + Sync>;
