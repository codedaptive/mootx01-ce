import Foundation
import Testing
import FactExtractionKit
@testable import FactExtractionKitProviders
import ModelRuntimeKit
import ModelRuntimeKitTestSupport

@Suite struct TemplateAdapterLoadTests {
    @Test(arguments: [
        (nil as LoRARefusal?, TemplateAdapterLoad.loaded),
        (.adapterNotInstalled(adapter: "a"), .notInstalled),
        (.resourceDenied(adapter: "a"), .refused(reason: "adapter a does not fit the memory budget")),
        (.malformedBaseManifest(reason: "bad"), .refused(reason: "base manifest is malformed: bad")),
    ])
    func templateAdapterLoadMapping(refusal: LoRARefusal?, expected: TemplateAdapterLoad) {
        #expect(templateAdapterLoad(refusal) == expected)
    }
}
