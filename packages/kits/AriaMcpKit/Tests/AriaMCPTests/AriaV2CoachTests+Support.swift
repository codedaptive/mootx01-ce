// AriaV2CoachTests+Support.swift: the success result envelope the coach trigger and envelope tests share.

import ServingLib
@testable import AriaMCP

/// Minimal non-error v2 success result envelope.
func successResult(text: String) -> JSONValue {
    .object([
        "content": .array([.object(["type": .string("text"), "text": .string(text)])]),
        "structuredContent": .object(["data": .object([:]), "meta": .object([:])]),
        "isError": .bool(false),
    ])
}
