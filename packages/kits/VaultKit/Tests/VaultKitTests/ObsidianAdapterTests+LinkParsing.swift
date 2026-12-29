import Testing
import Foundation
@testable import VaultKit

extension ObsidianAdapterTests {

    // MARK: - Standard-md link parsing

    @Test("parseStandardMDLinks: extracts [text](path.md) links")
    func parseStandardMDLinksBasic() {
        let body = "See [Alpha](notes/Alpha.md) and [Organic Chemistry](chem/Organic-Chemistry.md)."
        let links = ObsidianAdapter.parseStandardMDLinks(in: body)
        #expect(links.count == 2)
        #expect(links.contains { $0.target == "Alpha" && $0.alias == "Alpha" })
        #expect(links.contains { $0.target == "Organic-Chemistry" && $0.alias == "Organic Chemistry" })
    }

    @Test("parseStandardMDLinks: does not parse external http links")
    func parseStandardMDLinksSkipsExternal() {
        let body = "See [example](https://example.com/page.md) for details."
        let links = ObsidianAdapter.parseStandardMDLinks(in: body)
        #expect(links.isEmpty, "external http links must not be parsed as local note links")
    }

    @Test("parseAllLinks: unifies wikilinks and standard-md links, deduplicates")
    func parseAllLinksUnifies() {
        let body = "[[Alpha]] and [Beta](Beta.md) and [[Alpha]]"
        let links = ObsidianAdapter.parseAllLinks(in: body)
        let targets = links.map(\.target)
        #expect(targets.contains("Alpha"))
        #expect(targets.contains("Beta"))
        #expect(targets.filter { $0 == "Alpha" }.count == 1, "duplicates must be removed")
    }

    // MARK: - relativeMDPath helper

    @Test("relativeMDPath: root-level source → target path as-is")
    func relativeMDPathFromRoot() {
        let result = ObsidianAdapter.relativeMDPath(from: "", to: "notes/Alpha.md")
        #expect(result == "notes/Alpha.md")
    }

    @Test("relativeMDPath: same folder → filename only")
    func relativeMDPathSameFolder() {
        let result = ObsidianAdapter.relativeMDPath(from: "Folder", to: "Folder/Beta.md")
        #expect(result == "Beta.md")
    }

    @Test("relativeMDPath: cross-folder → relative climb")
    func relativeMDPathCrossFolder() {
        let result = ObsidianAdapter.relativeMDPath(from: "A/B", to: "C/D.md")
        #expect(result == "../../C/D.md")
    }

    // MARK: - Tag parsing

    @Test("# heading is not parsed as a tag")
    func headingIsNotTag() {
        let tags = ObsidianAdapter.parseTags(in: "# Heading\nText #realtag here")
        #expect(tags == ["realtag"])
    }
}
