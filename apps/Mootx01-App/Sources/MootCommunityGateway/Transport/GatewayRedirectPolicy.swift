/// What a transport does when the peer answers with a redirect.
public enum GatewayRedirectPolicy: Sendable, Equatable {

    /// Follow redirects, the URLSession default. Correct for the third-party
    /// lane, which has no endpoint pin to defeat.
    case follow

    /// Never follow a redirect; treat a 3xx as a transport failure.
    ///
    /// Required on the first-party lane. `URLSession` follows redirects by
    /// default, so without this a peer could answer the one contracted endpoint
    /// with a 3xx and have the request re-issued somewhere else — after the URL
    /// check has already passed, which is the one moment the endpoint pin is
    /// supposed to matter.
    case refuse
}
