use super::*;

pub fn open_catalog() -> Result<EstateCatalog, String> {
    crate::core::estate_open::catalog(None)
}
