/// The production `FdcFacts`: each method calls `lattice_lib::Fdc`, which builds the
/// bundled FDC frame on first use. Every `MootManager` and `proxy_lattice_snapshot` use
/// it; only unit tests substitute another `FdcFacts`, so that they build no FDC bundle.
pub(crate) struct LatticeFdc;
