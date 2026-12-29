/// What the bridge decides to do with one raw client line, decided BEFORE any
/// backend transport is touched.
///
/// There are THREE outcomes here, not two. Asking only "does it have an id?"
/// collapses a genuine id-less notification together with a frame that could not
/// be read at all, and routes both down the notification path — which is exactly
/// how a single malformed line desynchronizes a whole session.
enum FrameDisposition: Equatable {
    /// A valid JSON-RPC envelope carrying an `id`. Served on the request path
    /// with the client's id preserved. `method` and `id` are carried alongside
    /// the parsed value because the classifier has already proved both present,
    /// so no downstream site needs to re-check or supply a fallback.
    case request(parsed: JSONValue, method: String, id: JSONValue)
    /// A valid JSON-RPC envelope with no `id`: a real notification. Forwarded to
    /// both backends; no response is owed to the client.
    case notification
    /// Unreadable, or readable but not a JSON-RPC envelope. Answered at the
    /// bridge with a JSON-RPC error and forwarded to NO backend.
    case reject(code: Int, message: String)
}
