import AriaMCPWire

// MARK: - Tool projection

extension ToolProjection {
    static func memoryTool() -> ProjectedTool {
        ProjectedTool(
            name: "memory",
            description: """
                Anthropic memory_20250818 compatible. Manages a virtual /memories \
                filesystem backed by the MOOTx01 estate with governance: audit \
                trail, lineage, sensitivity, confirmation state. Commands: view, \
                create, str_replace, insert, delete, rename.
                """,
            inputSchema: withEstateID(objectSchema(
                properties: [
                    "command": stringSchema("One of: view, create, str_replace, insert, delete, rename."),
                    "path": stringSchema("Virtual path under /memories."),
                    "file_text": stringSchema("File content for create."),
                    "old_str": stringSchema("Text to find for str_replace."),
                    "new_str": stringSchema("Replacement text for str_replace. Omit to delete old_str."),
                    "view_range": .object([
                        "type": .array([.string("string"), .string("array")]),
                        "items": .object(["type": .string("integer")]),
                        "minItems": .integer(2),
                        "maxItems": .integer(2),
                        "description": .string(
                            "Optional line range for view: a 'start,end' string or a [start, end] integer pair. "
                            + "1-based; end -1 means end of file."),
                    ]),
                    "insert_line": integerSchema("Line number after which to insert (0 = beginning)."),
                    "insert_text": stringSchema("Text to insert."),
                    "old_path": stringSchema("Source path for rename."),
                    "new_path": stringSchema("Destination path for rename."),
                ],
                required: ["command"]
            )),
            provenance: .interface
        )
    }
}
