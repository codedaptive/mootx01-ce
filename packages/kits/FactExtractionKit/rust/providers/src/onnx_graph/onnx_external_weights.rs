use super::onnx_external_locations;
use std::path::{Component, Path};

pub(crate) fn onnx_external_weights(directory: &Path) -> Result<Vec<String>, ()> {
    let model = std::fs::read(directory.join("model.onnx")).map_err(|_| ())?;
    let locations = onnx_external_locations(&model).ok_or(())?;
    if locations.iter().all(|location| plain_file(directory, location)) {
        Ok(locations)
    } else {
        Err(())
    }
}

fn plain_file(directory: &Path, location: &str) -> bool {
    let path = Path::new(location);
    let mut components = path.components();
    !location.is_empty()
        && !location.contains(['/', '\\'])
        && location != "."
        && location != ".."
        && !path.is_absolute()
        && matches!((components.next(), components.next()), (Some(Component::Normal(_)), None))
        && directory.join(path).is_file()
}
