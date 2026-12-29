// swift-tools-version: 6.2
//
// AriaLexiconLib: the ARIA grammar as data. One noun, nine verbs, four
// adjective categories, and the verb-noun acceptance matrix. Pure lookups over that fixed vocabulary; what a
// verb does belongs to its consumers. The prose statement of the grammar is ARIA_LEXICON.md.
//
// Depends on no other package. Consumers take their vocabulary from this
// module; AGENTS.md lists the exceptions.

import PackageDescription

let package = Package(
    name: "AriaLexiconLib",
    platforms: [
        .macOS("27.0"),
        .iOS("27.0"),
    ],
    products: [
        .library(
            name: "AriaLexiconLib",
            targets: ["AriaLexiconLib"]
        ),
    ],
    targets: [
        .target(
            name: "AriaLexiconLib"
        ),
        .testTarget(
            name: "AriaLexiconLibTests",
            dependencies: ["AriaLexiconLib"]
        ),
    ]
)
