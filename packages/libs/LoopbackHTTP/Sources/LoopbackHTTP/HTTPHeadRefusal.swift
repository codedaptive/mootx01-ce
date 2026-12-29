// HTTPHeadRefusal.swift
//
// Why a request head is refused: `HTTPRequest.parseHeadThrowing` throws it, and
// `HTTPRequest.bareLineBreak(in:partial:)` returns its two line-break cases. Every
// refusal is answered 400; `parseHead` and `readOutcome` give it as `.refused(status: 400)`.

/// The reason a request head is refused, one case per class of malformed head.
public enum HTTPHeadRefusal: Error, Sendable, Equatable, Hashable {
    /// PH-X9: the head does not end in CR LF CR LF.
    case missingTerminator
    /// PH-X1: the head bytes are not UTF-8.
    case notUTF8
    /// PH-X2: an LF not immediately preceded by CR.
    case bareLF
    /// PH-X3: a CR not immediately followed by LF.
    case bareCR
    /// PH-X4: the request line has fewer than two SP-separated parts.
    case shortRequestLine
    /// PH-X5: a header line starts with SP or HTAB (obs-fold).
    case obsFold
    /// PH-X6: a field name is not a token (`HTTPRequest.isFieldNameToken` is false).
    case invalidFieldName
    /// PH-X7: a Content-Length value that `ContentLength.parse` gives as `.invalid`.
    case invalidContentLength
    /// PH-X8: a valid Content-Length whose length differs from an earlier one.
    case differingContentLength
}
