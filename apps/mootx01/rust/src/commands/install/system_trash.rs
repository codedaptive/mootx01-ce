use super::TrashPath;

pub fn system_trash() -> TrashPath {
    Box::new(|p| trash::delete(p).map_err(|e| e.to_string()))
}
