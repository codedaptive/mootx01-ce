import Foundation
import Testing
@testable import ModelRuntimeKit

extension InstalledModelPackageTests {
    @Test("A JSON integer is only an integer literal, as serde reads it")
    func integerLiterals() throws {
        func value(_ text: String) throws -> Any? { (try JSONSerialization.jsonObject(with: Data("[\(text)]".utf8)) as? [Any])?.first }
        #expect(JSONIntegerLiteral.int64(try value("2")) == 2)
        #expect(JSONIntegerLiteral.int64(try value("-1")) == -1)
        for text in ["2.0", "2e0", "true", #""2""#, "100000000000000000000"] {
            #expect(JSONIntegerLiteral.int64(try value(text)) == nil, "\(text)")
        }
        #expect(JSONIntegerLiteral.keysAreIntegerLiterals(Data(#"{"schema_version":2,"max_tokens":7}"#.utf8), keys: ["schema_version", "max_tokens"]))
        #expect(!JSONIntegerLiteral.keysAreIntegerLiterals(Data(#"{"schema_version":2.0}"#.utf8), keys: ["schema_version"]))
    }
}
