// OptionSyntaxTests.swift
//
// R-218 (as corrected 0.185.2; K-273): a declared long option reads as
// ArgumentParser 1.8.2 reads it. These are the Swift side of the R-218 twins;
// the Rust side is written under the same names (R-14) in rust/src/cli/
// (read_long_option_tests.rs and parse_preference_tests.rs). Swift is the reference and is not changed: each assertion pins
// what ArgumentParser does.
//
// A refusal is checked by its usage exit (64), not by its text: ArgumentParser
// words its own missing-value and unexpected-value errors.

#if os(macOS)
import ArgumentParser
import Testing
@testable import mootx01

@Suite("Option syntax (R-218)")
struct OptionSyntaxTests {

    /// The usage exit a refused parse exits with, or nil when the parse is accepted.
    private func usageExit<T: ParsableCommand>(_ type: T.Type, _ args: [String]) -> Int32? {
        do {
            _ = try T.parse(args)
            return nil
        } catch {
            return T.exitCode(for: error).rawValue
        }
    }

    @Test("the = form and the separate form give the same value; the value is everything after the first =")
    func theEqualsFormAndTheSeparateFormGiveTheSameValue() throws {
        #expect(try ServeCommand.parse(["--db", "work"]).db == "work")
        #expect(try ServeCommand.parse(["--db=work"]).db == "work")
        #expect(try ServeCommand.parse(["--db=a=b"]).db == "a=b")
        #expect(try QueryCommand.parse(["v", "--db", "work"]).db == "work")
        #expect(try QueryCommand.parse(["v", "--db=work"]).db == "work")
        #expect(try QueryCommand.parse(["v", "--db=a=b"]).db == "a=b")
    }

    @Test("a separate dash-leading value is refused, and the = form takes it")
    func aDashLeadingSeparateValueIsRefusedAndTheEqualsFormTakesIt() throws {
        for args in [["--db", "-x"], ["--db", "-5"], ["--db", "--"]] {
            #expect(usageExit(ServeCommand.self, args) == 64, "serve \(args) must be refused with the usage exit")
        }
        #expect(usageExit(QueryCommand.self, ["v", "--db", "-x"]) == 64, "query v --db -x must be refused")
        #expect(try ServeCommand.parse(["--db=-x"]).db == "-x")
        #expect(try QueryCommand.parse(["v", "--db=-x"]).db == "-x")
    }

    @Test("an empty = reads as the bare option: it takes the next token, or is the missing-value refusal")
    func anEmptyEqualsReadsAsTheBareOption() throws {
        #expect(try ServeCommand.parse(["--db=", "work"]).db == "work")
        #expect(usageExit(ServeCommand.self, ["--db="]) == 64, "serve --db= at the end must be refused")
        #expect(usageExit(ServeCommand.self, ["--db=", "-x"]) == 64, "serve --db= -x must be refused")
        #expect(usageExit(ServeCommand.self, ["--db=", "--"]) == 64, "serve --db= -- must be refused")
    }

    @Test("a separate empty token and a lone dash are values")
    func aSeparateEmptyTokenAndALoneDashAreValues() throws {
        #expect(try ServeCommand.parse(["--db", ""]).db == "")
        #expect(try ServeCommand.parse(["--db", "-"]).db == "-")
    }

    @Test("a flag takes no value: --name= reads as the bare flag, an attached value is refused")
    func aFlagRefusesAnAttachedValue() throws {
        #expect(try QueryCommand.parse(["v", "--json="]).json == true)
        #expect(usageExit(QueryCommand.self, ["v", "--json=x"]) == 64, "query v --json=x must be refused")
        #expect(try ServeCommand.parse(["--frozen="]).frozen == true)
        #expect(usageExit(ServeCommand.self, ["--frozen=x"]) == 64, "serve --frozen=x must be refused")
    }

    @Test("everything after the terminator is a tail token")
    func everythingAfterTheTerminatorIsATailToken() throws {
        let calls: [(args: [String], tail: [String], db: String?)] = [
            (["v", "--", "--db", "x"], ["--", "--db", "x"], nil),
            (["v", "--", "--db=x"], ["--", "--db=x"], nil),
            (["v", "--db=w", "--", "--k", "v"], ["--", "--k", "v"], "w"),
        ]
        for (args, tail, db) in calls {
            let call = try BotLinkCommand.Call.parse(args)
            #expect(call.verb == "v", "botlink call \(args): verb")
            #expect(call.remaining == tail, "botlink call \(args): the terminator itself stays in the tail")
            #expect(call.options.db == db, "botlink call \(args): db")
            #expect(call.options.http == nil && call.args == nil, "botlink call \(args): no other declared option")
        }
        let floors: [(args: [String], values: [String])] = [
            (["--", "--db", "x"], ["--", "--db", "x"]),
            (["--", "--db=x"], ["--", "--db=x"]),
            (["-0.5"], ["-0.5"]),
        ]
        for (args, values) in floors {
            let floor = try FactsFloorCommand.parse(args)
            #expect(floor.values == values, "facts floor \(args): every token stays in values")
            #expect(floor.db == nil, "facts floor \(args): no db option is consumed")
            if args.first == "--" {
                #expect(floor.values.count > 1, "facts floor \(args): run() refuses multiple values")
            }
        }
    }

    /// The preference twins use a supported key and value without opening an estate.
    @Test("preference get reads attached db before key")
    func preferenceGetReadsAttachedDbBeforeKey() throws {
        let get = try PreferenceGetCommand.parse(["--db=work", "fact_extractor"])
        #expect(get.db == "work" && get.key == "fact_extractor")
    }

    /// A separate option value is consumed before filling the required key.
    @Test("preference get reads separate db before key")
    func preferenceGetReadsSeparateDbBeforeKey() throws {
        let get = try PreferenceGetCommand.parse(["--db", "work", "fact_extractor"])
        #expect(get.db == "work" && get.key == "fact_extractor")
    }

    /// Declared options may precede or separate the ordered key and value.
    @Test("preference set reads db before positionals")
    func preferenceSetReadsDbBeforePositionals() throws {
        for args in [
            ["--db=work", "fact_extractor", "apple"],
            ["--db", "work", "fact_extractor", "apple"],
            ["fact_extractor", "--db=work", "apple"],
            ["fact_extractor", "--db", "work", "apple"],
            ["fact_extractor", "apple", "--db=work"],
        ] {
            let set = try PreferenceSetCommand.parse(args)
            #expect(set.db == "work" && set.key == "fact_extractor" && set.value == "apple", "\(args)")
        }
    }

    /// The terminator is syntax, not a substitute for a missing key or value.
    @Test("preference terminator does not supply a missing positional")
    func preferenceTerminatorDoesNotSupplyAMissingPositional() {
        #expect(usageExit(PreferenceGetCommand.self, ["--"]) == 64)
        #expect(usageExit(PreferenceSetCommand.self, ["fact_extractor", "--"]) == 64)
        #expect(usageExit(PreferenceSetCommand.self, ["--"]) == 64)
    }

    /// After the terminator even option-shaped tokens are positional arguments.
    @Test("preference terminator leaves later tokens positional")
    func preferenceTerminatorLeavesLaterTokensPositional() throws {
        for key in ["fact_extractor", "--db=work", "--help", "-", ""] {
            let get = try PreferenceGetCommand.parse(["--", key])
            #expect(get.key == key && get.db == nil, "get -- \(key)")
        }
        for args in [
            ["--", "fact_extractor", "apple"],
            ["fact_extractor", "--", "apple"],
        ] {
            let set = try PreferenceSetCommand.parse(args)
            #expect(set.key == "fact_extractor" && set.value == "apple" && set.db == nil, "\(args)")
        }
        let set = try PreferenceSetCommand.parse(["fact_extractor", "--", "--help"])
        #expect(set.key == "fact_extractor" && set.value == "--help" && set.db == nil)
        // A lone dash and an empty token are also positionals before a terminator.
        for key in ["-", ""] {
            #expect(try PreferenceGetCommand.parse([key]).key == key)
        }
    }

    /// Help is recognised before either positional, between them, or after them.
    @Test("preference help is recognised between positionals")
    func preferenceHelpIsRecognisedBetweenPositionals() {
        for help in ["--help", "-h"] {
            #expect(usageExit(PreferenceGetCommand.self, ["--db", "work", help]) == 0)
            #expect(usageExit(PreferenceSetCommand.self, ["fact_extractor", help]) == 0)
            #expect(usageExit(PreferenceSetCommand.self, ["--db", "work", help]) == 0)
            #expect(usageExit(PreferenceGetCommand.self, [help]) == 0)
            #expect(usageExit(PreferenceSetCommand.self, [help]) == 0)
            #expect(usageExit(PreferenceSetCommand.self, ["fact_extractor", "apple", help]) == 0)
        }
    }

    /// Unknown dash-leading tokens and excess positionals are usage errors.
    @Test("preference unknown options are not positionals")
    func preferenceUnknownOptionsAreNotPositionals() {
        for args in [["--unknown"], ["-x"], ["fact_extractor", "extra"]] {
            #expect(usageExit(PreferenceGetCommand.self, args) == 64, "get \(args)")
        }
        for args in [["--unknown", "apple"], ["fact_extractor", "--unknown"], ["fact_extractor", "apple", "extra"]] {
            #expect(usageExit(PreferenceSetCommand.self, args) == 64, "set \(args)")
        }
    }

    /// Before a key, db keeps the shared attached, empty and dash-value rules.
    @Test("preference option values follow R-218 before positionals")
    func preferenceOptionValuesFollowR218BeforePositionals() throws {
        for (args, db) in [
            (["--db=", "work", "fact_extractor"], "work"),
            (["--db=-x", "fact_extractor"], "-x"),
            (["--db", "", "fact_extractor"], ""),
            (["--db", "-", "fact_extractor"], "-"),
        ] {
            let get = try PreferenceGetCommand.parse(args)
            #expect(get.key == "fact_extractor" && get.db == db, "\(args)")
        }
        for args in [["--db"], ["--db="], ["--db", "-x"], ["--db=", "--"]] {
            #expect(usageExit(PreferenceGetCommand.self, args) == 64, "\(args)")
        }
    }

    @Test("the = form is split before a positional: the option takes its value and no positional takes it")
    func theEqualsFormIsSplitBeforeAPositional() throws {
        let floor = try FactsCommand.parseAsRoot(["floor", "--db=x"]) as? FactsFloorCommand
        #expect(floor?.db == "x", "facts floor --db=x: db")
        #expect(floor?.values.isEmpty == true, "facts floor --db=x: no positional value")
        let floorWithValue = try FactsCommand.parseAsRoot(["floor", "0.5", "--db=x"]) as? FactsFloorCommand
        #expect(floorWithValue?.db == "x" && floorWithValue?.values == ["0.5"], "facts floor 0.5 --db=x")
        let effort = try RecallEffortCommand.parse(["--db=x"])
        #expect(effort.db == "x" && effort.level == nil, "recall-effort --db=x: no level taken")
        let pick = try CandidatePickCommand.parse(["--db=x"])
        #expect(pick.db == "x" && pick.pick == nil, "candidate-pick --db=x: no pick taken")
        let judge = try JevJudgeCommand.parse(["--db=x"])
        #expect(judge.db == "x" && judge.judge == nil, "jev-judge --db=x: no switch taken")
        let install = try ModelsCommand.parseAsRoot(["install", "id", "--db=x"]) as? ModelsInstallCommand
        #expect(install?.db == "x" && install?.id == "id", "models install id --db=x: db x, id id")
        let installFirst = try ModelsCommand.parseAsRoot(["install", "--db=x", "id"]) as? ModelsInstallCommand
        #expect(installFirst?.db == "x" && installFirst?.id == "id", "models install --db=x id")
    }
}
#endif
