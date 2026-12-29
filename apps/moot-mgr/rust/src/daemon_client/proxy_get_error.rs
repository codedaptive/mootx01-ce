/// Distinct refusals from the daemon GET core; the public `get` maps all to `None`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ProxyGetError {
    /// Body bytes reached the exclusive cap; no partial payload is returned.
    ResponseTooLarge,
    /// The total request budget expired or a socket operation timed out.
    Timeout,
    /// The host and port could not be parsed as a numeric socket address.
    InvalidAddress,
    /// A connection, request write, or response read failed without timing out.
    Io,
    /// The response head exhausted its byte bound before its CRLFCRLF terminator.
    HeadTooLarge,
    /// The response head ended prematurely or its status code could not be parsed.
    MalformedHead,
    /// The daemon returned a parsed HTTP status other than 200; redirects are not followed.
    Status(u16),
}
