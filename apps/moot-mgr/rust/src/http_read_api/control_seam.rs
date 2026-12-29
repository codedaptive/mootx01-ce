//! `ControlSeam`: the test-only hooks on the accepted control-request path.

/// Test-only hooks on the accepted control-request path. They let a test prove that a
/// request is inside the real dispatcher (holding the manager mutex alone cannot show
/// that) and that the accept loop has finished serving the connection. Installed with
/// `with_control_seam` before the API is shared; absent from every production build.
#[cfg(test)]
pub(crate) struct ControlSeam {
    /// Runs at the top of `apply_control`, before any verb work, with the request path.
    /// It may block: the accept thread stays inside dispatch until it returns.
    pub(crate) on_dispatch_entry: Box<dyn Fn(&str) + Send + Sync>,
    /// Runs on the accept thread after `serve` returns for each accepted connection, on any OS.
    /// The return does not prove a reply or close: a failed read sends none, write errors are ignored.
    pub(crate) on_control_served: Box<dyn Fn() + Send + Sync>,
}
