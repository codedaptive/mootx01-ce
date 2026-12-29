import Testing
@testable import GeniusLocusKit

@Suite("Lexical depth")
struct LexicalDepthTests {
    @Test func depthDefaultsAndIsPerCoordinator() async {
        let first = GeniusLocusKit()
        #expect(await first.lexicalDepth == 1000)
        await first.setLexicalDepthForTests(7)
        #expect(await first.lexicalDepth == 7)

        let second = GeniusLocusKit()
        #expect(await second.lexicalDepth == 1000)
    }
}
