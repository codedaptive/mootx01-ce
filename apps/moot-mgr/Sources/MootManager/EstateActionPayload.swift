// EstateActionPayload.swift
//
// The body of the estate setup POST routes (`/api/lane/estate/create`, `open`,
// `migrate`, `recover`, `cancel`). moot-mgr reads no argument back from the
// reply, so the target is the value it sent.

/// The action, its target as the request named it (ids lowercased), and the
/// lifecycle state the reply carried; `lifecycle` is not written when the reply
/// was envelope-only.
struct EstateActionPayload: Encodable, Equatable, Sendable {
    let action: String
    let target: String
    let lifecycle: EstateLifecyclePayload?
}
