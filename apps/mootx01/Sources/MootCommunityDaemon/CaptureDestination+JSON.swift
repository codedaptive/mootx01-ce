// CaptureDestination+JSON.swift
// JSON encoding of CaptureDestination.

import AriaMCP
import ServingLib

extension CaptureDestination {
    func toJSONValue() -> JSONValue {
        .object(["id": .string(id), "title": .string(title), "detail": .string(detail)])
    }
}
