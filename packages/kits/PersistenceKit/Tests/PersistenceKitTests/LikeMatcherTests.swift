// LikeMatcherTests.swift
//
// The `StoragePredicate.like` rule as the InMemory backend evaluates it
// (`LikeMatcher.matches`), and `StoragePredicate.escapeLikeLiteral`. The

import Testing
@testable import PersistenceKit

struct LikeMatcherTests {
    @Test func escapeLikeLiteralEscapesBothWildcardsAndTheEscape() {
        #expect(StoragePredicate.escapeLikeLiteral("50%_off\\", escape: "\\") == "50\\%\\_off\\\\")
        #expect(StoragePredicate.escapeLikeLiteral("a!b", escape: "!") == "a!!b")
        #expect(StoragePredicate.escapeLikeLiteral("plain", escape: "!") == "plain")
    }

    @Test func matchesFollowsTheSQLiteRule() {
        #expect(LikeMatcher.matches("abc", pattern: "a_c", escape: nil))
        #expect(!LikeMatcher.matches("ac", pattern: "a_c", escape: nil))
        #expect(LikeMatcher.matches("a\nc", pattern: "a_c", escape: nil))
        #expect(LikeMatcher.matches("aéc", pattern: "a_c", escape: nil))
        #expect(LikeMatcher.matches("a\nbc", pattern: "a%c", escape: nil))
        #expect(LikeMatcher.matches("ABC", pattern: "abc", escape: nil))
        #expect(!LikeMatcher.matches("éa", pattern: "Éa", escape: nil))
        #expect(LikeMatcher.matches("a%c", pattern: "a!%c", escape: "!"))
        #expect(!LikeMatcher.matches("abc", pattern: "a!%c", escape: "!"))
        #expect(!LikeMatcher.matches("abc!", pattern: "abc!", escape: "!"))
        #expect(LikeMatcher.matches("ac", pattern: "a_c", escape: "_"))
        #expect(LikeMatcher.matches("xaabaab", pattern: "%aab", escape: nil))
        #expect(LikeMatcher.matches("", pattern: "%", escape: nil))
        #expect(!LikeMatcher.matches("", pattern: "_", escape: nil))
        #expect(!LikeMatcher.matches("abcd", pattern: "abc", escape: nil))
    }

    /// `_` is one Unicode scalar, as SQLite's is one UTF-8 character: "e"
    /// followed by a combining acute is one Character and two scalars.
    @Test func underscoreIsOneScalarNotOneCharacter() {
        #expect(LikeMatcher.matches("e\u{301}", pattern: "__", escape: nil))
        #expect(!LikeMatcher.matches("e\u{301}", pattern: "_", escape: nil))
    }
}
