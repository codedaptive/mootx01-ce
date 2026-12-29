import Foundation

public struct TemplateAdapterTable: Sendable, Equatable {
    public let rows: [TemplateAdapterRow]

    private struct Document: Decodable {
        let rows: [TemplateAdapterRow]
    }

    public init(rows: [TemplateAdapterRow]) throws {
        var seen: Set<String> = []
        for row in rows {
            if let refusal = templateAdapterRowShapeRefusal(row) {
                throw FactExtractionError.invalidRequest(refusal)
            }
            guard seen.insert(row.template).inserted else {
                throw FactExtractionError.invalidRequest("template adapter table names \(row.template) twice")
            }
        }
        self.rows = rows
    }

    public init(json: Data) throws {
        let document: Document
        do {
            document = try JSONDecoder().decode(Document.self, from: json)
        } catch {
            throw FactExtractionError.invalidRequest("template adapter table: \(error)")
        }
        try self.init(rows: document.rows)
    }

    public func row(for template: String) -> TemplateAdapterRow? {
        rows.first { $0.template == template }
    }
}
