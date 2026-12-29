//! Contract C16 v3 conformance: the finder router against project 2's fixture
//! (`Tests/Conformance/kgf_router_parity_v2.json`, exported by the model lab's
//! reference implementation, `finders/p2_router.py` 7849f4d, over
//! `kgf_router_config_v2.json`) and the score byte
//! against `signal_quant_v1.json`. Mirror of Swift
//! `FactFinderRouterConformanceTests`; both ports read the same files.
mod config;
mod json_text;
mod routing;
mod support;
