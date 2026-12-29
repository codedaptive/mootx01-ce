use super::{FdcFacts, LatticeFdc};

impl FdcFacts for LatticeFdc {
    fn label(&self, code: &str) -> Option<String> {
        lattice_lib::Fdc::label(code)
    }

    fn is_available(&self) -> bool {
        lattice_lib::Fdc::is_available()
    }

    fn data_version(&self) -> String {
        lattice_lib::Fdc::data_version().to_string()
    }
}
