//! The accept-loop entry points behind `run_http_loop` and
//! `run_http_dispatcher`: `serve_http`, `spawn_http_server`,
//! `spawn_http_dispatcher`, `HttpServerHandle`, `HttpGates` and
//! `http_gates_from_env`, one per file in `serve_loop/`. The module is
//! private: production reaches it through `run_http_dispatcher`, crate
//! tests also through `run_http_loop`, and `rust/tests` through `http_server::test_seams`,
//! compiled under test or the dev-only `test-seams` feature.

mod http_gates;
mod http_gates_from_env;
mod http_server_handle;
mod http_server_handle_lifecycle;
mod serve_http;
mod spawn_http_dispatcher;
mod spawn_http_server;

pub use http_gates::HttpGates;
pub use http_gates_from_env::http_gates_from_env;
pub use http_server_handle::HttpServerHandle;
pub use serve_http::serve_http;
pub(crate) use spawn_http_dispatcher::spawn_http_dispatcher;
pub use spawn_http_server::spawn_http_server;
