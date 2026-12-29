import AriaMCPWire
import ServingLib

/// The shape checks of a `moot_dataset_query` call: its `where` predicate
/// tree and its `order_by` entries.
extension AriaV2DataMobilityRequest {
    static func validateDatasetPredicate(
        _ value: JSONValue,
        depth: Int,
        nodeCount: inout Int,
        path: String
    ) throws {
        guard depth <= 8 else { throw invalid(path, "Dataset predicates may be at most 8 levels deep.") }
        nodeCount += 1
        guard nodeCount <= 128 else { throw invalid(path, "Dataset predicates may contain at most 128 nodes.") }
        guard let object = value.objectValue else { throw invalid(path, "Dataset predicates must be objects.") }
        // Key sets compare on UTF-8 bytes (AriaV2ArgumentDecoder.declaresExactly).
        let keys = Array(object.keys)

        for compound in ["and", "or"] where object[compound] != nil {
            guard AriaV2ArgumentDecoder.declaresExactly(keys, [compound]), let children = object[compound]?.arrayValue, !children.isEmpty else {
                throw invalid(path, "Compound predicates must contain only one non-empty '\(compound)' array.")
            }
            for (index, child) in children.enumerated() {
                try validateDatasetPredicate(
                    child, depth: depth + 1, nodeCount: &nodeCount,
                    path: "\(path).\(compound)[\(index)]")
            }
            return
        }

        guard let column = object["col"]?.stringValue, !column.isEmpty,
              let operation = object["op"]?.stringValue else {
            throw invalid(path, "Leaf predicates require non-empty col and op strings.")
        }
        if ["is_null", "is_not_null"].contains(operation) {
            guard AriaV2ArgumentDecoder.declaresExactly(keys, ["col", "op"]) else {
                throw invalid(path, "Null predicates accept col and op only.")
            }
            return
        }
        guard ["eq", "neq", "lt", "lte", "gt", "gte"].contains(operation),
              AriaV2ArgumentDecoder.declaresExactly(keys, ["col", "op", "val"]), let scalar = object["val"] else {
            throw invalid(path, "Comparison predicates require exactly col, op, and val.")
        }
        switch scalar {
        case .string, .integer, .double:
            break
        case .bool where operation == "eq" || operation == "neq":
            break
        default:
            throw invalid(path + ".val", "Comparison values must be non-null scalars; booleans support eq or neq only.")
        }
    }

    static func validateDatasetOrder(_ values: [JSONValue]) throws {
        for (index, value) in values.enumerated() {
            let path = "order_by[\(index)]"
            guard let object = value.objectValue,
                  AriaV2ArgumentDecoder.undeclaredKeys(object.keys, declared: ["col", "dir"]).isEmpty,
                  let column = object["col"]?.stringValue, !column.isEmpty else {
                throw invalid(path, "Sort entries require a non-empty col and optional dir.")
            }
            if let direction = object["dir"] {
                guard let direction = direction.stringValue, ["asc", "desc"].contains(direction) else {
                    throw invalid(path + ".dir", "Sort direction must be asc or desc.")
                }
            }
        }
    }
}
