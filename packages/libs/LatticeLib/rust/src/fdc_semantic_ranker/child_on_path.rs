// fdc_semantic_ranker/child_on_path.rs — child_on_path, the next code below a node on a code's path.

use crate::fdc_frame::FdcFrame;

pub(super) fn child_on_path(code: &str, node: &str, frame: &FdcFrame) -> Option<String> {
    let mut path = frame.ancestors(code);
    path.push(code.to_owned());
    let index = path.iter().position(|entry| entry == node)?;
    path.get(index + 1).cloned()
}
