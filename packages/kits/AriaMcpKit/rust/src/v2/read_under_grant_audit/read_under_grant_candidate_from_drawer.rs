use locus_kit::drawer::Drawer;

use super::ReadUnderGrantCandidate;

impl From<&Drawer> for ReadUnderGrantCandidate {
    fn from(drawer: &Drawer) -> Self {
        Self { id: drawer.id.clone(), sensitivity: drawer.adjective_sensitivity() }
    }
}
