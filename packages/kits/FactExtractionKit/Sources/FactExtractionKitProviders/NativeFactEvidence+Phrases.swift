import FactExtractionKit
import Foundation

extension NativeFactEvidence {
    static func phrases(_ predicate: String) -> [(String, CanonicalFactPolarity)] {
        let positive: [String], negative: [String]
        switch predicate {
        case "birthday_on": positive = ["'s birthday is ", "’s birthday is ", "'s birthday is on ", "’s birthday is on "]
            negative = ["'s birthday is not ", "’s birthday is not ", "'s birthday is not on ", "’s birthday is not on "]
        case "works_at": positive = [" works at ", " works for ", " work at ", " work for ", " works at a company called ", " works for a company called ", " work at a company called ", " work for a company called ", " is employed by ", " am employed by "]
            negative = [" does not work at ", " doesn't work at ", " do not work at ", " don't work at "]
        case "has_role": positive = [" is a ", " is an ", " am a ", " am an ", "'m a ", "'m an ", " works as a ", " work as a "]
            negative = [" is not a ", " am not a "]
        case "has_qualification": positive = [" holds a qualification in ", " has a degree in ", " have a degree in ", " is certified in ", " am certified in "]; negative = []
        case "other_fact": positive = [" is ", " am ", " was "]; negative = [" is not ", " am not ", " was not "]
        case "has_skill": positive = [" is skilled in ", " am skilled in "]; negative = []
        case "prefers": positive = [" prefers ", " prefer ", " loves ", " love ", " loves to ", " love to ", " likes ", " like ", " love making "]
            negative = [" does not like ", " do not like ", " don't like ", " doesn't like "]
        case "dislikes": positive = [" dislikes ", " dislike ", " hates ", " hate "]; negative = []
        case "studies_at": positive = [" studies at ", " study at ", " attends ", " attend "]; negative = []
        case "studies_subject": positive = [" studies ", " study ", " am studying ", " is studying "]; negative = []
        case "lives_in": positive = [" lives in ", " live in "]; negative = [" does not live in ", " do not live in "]
        case "moved_to": positive = [" moved to "]; negative = []
        case "has_pet": positive = [" has a dog named ", " have a dog named ", " has a cat named ", " have a cat named ", " has a pet named ", " have a pet named "]; negative = []
        case "owns": positive = [" owns ", " own "]; negative = [" does not own ", " do not own "]
        case "purchased": positive = [" purchased ", " bought "]; negative = []
        case "subscribes_to": positive = [" subscribes to ", " subscribe to "]; negative = []
        case "visited_place": positive = [" visited "]; negative = []
        case "attended_event": positive = [" attended "]; negative = []
        case "working_on": positive = [" is working on ", " am working on ", "'m working on "]; negative = []
        case "has_goal": positive = [" has a goal of ", " have a goal of "]; negative = []
        case "achieved": positive = [" achieved "]; negative = []
        case "partner_of": positive = [" is married to ", " am married to "]; negative = []
        case "related_to": positive = [" is related to ", " am related to "]; negative = []
        case "anniversary_on": positive = ["'s anniversary is ", "’s anniversary is "]; negative = []
        case "married_on": positive = [" married on "]; negative = []
        case "event_on": positive = [" is on ", " was on ", " is "]; negative = []
        case "due_on": positive = [" is due on "]; negative = []
        case "regularly_does": positive = [" regularly does ", " regularly do "]; negative = []
        case "has_constraint": positive = [" is allergic to ", " am allergic to ", "'m allergic to "]; negative = []
        case "plans_to": positive = [" plans to ", " plan to "]; negative = []
        case "has_appointment": positive = [" has an appointment with ", " have an appointment with "]; negative = []
        case "recommended": positive = [" recommends ", " recommend "]; negative = []
        case "instructed": positive = [" instructed "]; negative = []
        default: positive = []; negative = []
        }
        return positive.flatMap { [($0, CanonicalFactPolarity.positive), ($0.replacingOccurrences(of: "'", with: "’"), .positive)] }
            + negative.flatMap { [($0, CanonicalFactPolarity.negative), ($0.replacingOccurrences(of: "'", with: "’"), .negative)] }
    }
}
