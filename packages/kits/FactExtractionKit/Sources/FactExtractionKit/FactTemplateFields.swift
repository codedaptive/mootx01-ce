import Foundation

public struct FactTemplateFields: Codable, Equatable, Sendable {
    public let fields: [String]
    public let fieldTypes: [String: String]
    public let requiredFields: [String]
    public let requiredAnyOf: [[String]]?
    public let modelListAlias: String?
    public let modelFieldAliases: [String:String]?
    enum CodingKeys: String, CodingKey {
        case fields, fieldTypes = "field_types", requiredFields = "required_fields", requiredAnyOf = "required_any_of", modelListAlias = "model_list_alias", modelFieldAliases = "model_field_aliases"
    }
    public init(fields:[String],fieldTypes:[String:String],requiredFields:[String],requiredAnyOf:[[String]]?,modelListAlias:String?=nil,modelFieldAliases:[String:String]?=nil) {
        self.fields=fields;self.fieldTypes=fieldTypes;self.requiredFields=requiredFields;self.requiredAnyOf=requiredAnyOf
        self.modelListAlias=modelListAlias;self.modelFieldAliases=modelFieldAliases
    }
    public func modelField(_ field:String) -> String { modelFieldAliases?[field] ?? field }
    public func modelList(_ selection:FactTemplateSelection) -> String { modelListAlias ?? selection.key }

}
