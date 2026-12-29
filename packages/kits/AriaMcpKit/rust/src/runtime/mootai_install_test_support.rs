//! The install tests' support helpers (`scenario_root`, `write_lattice_config`,
//! `assert_installed_sibling_child`, `write_mootai_fixture`), one per file under
//! `mootai_install_test_support/`. A dev-only test-seam module, not product API: the install
//! tests in rust/tests/integration import it as `aria_mcp::runtime::mootai_install_test_support`,
//! and the in-lib tests as `crate::runtime::mootai_install_test_support`.

mod assert_installed_sibling_child;
mod scenario_root;
#[cfg(feature = "native-classifier")]
mod write_lattice_config;
mod write_mootai_fixture;

pub use assert_installed_sibling_child::assert_installed_sibling_child;
pub use scenario_root::scenario_root;
#[cfg(feature = "native-classifier")]
pub use write_lattice_config::write_lattice_config;
pub use write_mootai_fixture::write_mootai_fixture;
