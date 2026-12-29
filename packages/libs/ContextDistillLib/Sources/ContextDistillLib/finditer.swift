// finditer.swift
// Dispatch over the hand-written scanners for all 26 compiled regex constants in
// distill_plus_converter.py, plus the 4 from record_shape_classifier.py
// used in the intent path.
//
// IMPORTANT: NO regex engine is used anywhere in these scanner files (the *REFinditer.swift
// files, trailerRESearch.swift and their helpers).
// NSRegularExpression and Swift Regex are both forbidden.
// Each scanner is a state machine that mirrors Python Unicode semantics.
//
// Reference patterns (verbatim from distill_plus_converter.py):
//   TRAILER_RE           = r"(?P<trailer>\s+\(\*\[\s.*?\s\]\*\))\s*$"  (re.DOTALL)
//   PIPE_SPLIT_RE        = r"\s+\|\s+"
//   INLINE_NUMBERED_RE   = r"(?:^|\s)(?P<marker>\d+[.)]\s+)"
//   LIST_MARKER_RE       = r"^\s*(?:[-*+•]|\d+[.)])\s+"
//   WORD_RE              = r"[A-Za-z0-9]+(?:['-][A-Za-z0-9]+)*"
//   NUMBER_RE            = r"\b\d+(?:[.,]\d+)?\b"
//   DATE_RE              = r"\b(?:\d{4}-\d{2}-\d{2}(?:T\d{2}:\d{2}(?::\d{2})?)?|\d{1,2}[/-]\d{1,2}[/-]\d{2,4}|\d{4})\b"
//   CAPITALIZED_RE       = r"\b[A-Z][A-Za-z0-9_-]+\b"
//   GREETING_PREFIX_RE   = r"^\s*(?:(?:hi|hello|hey|good morning|good afternoon|good evening)(?:\s+there)?[!,.\s]*|(?:thanks|thank you)(?:\s+so much)?[!,.\s]+)"  (re.IGNORECASE)
//   GREETING_ONLY_RE     = r"^\s*(?:hi|hello|hey|good morning|good afternoon|good evening|thanks|thank you|bye|goodbye)(?:\s+(?:there|for now|so much))?[!,.\s]*$"  (re.IGNORECASE)
//   DIALOGUE_FILLER_ONLY_RE = r"^\s*(?:exactly|precisely|absolutely|sure|right|okay|ok|oh[, ]+tell me about it|that(?:'s| is) (?:great|wonderful|lovely|fantastic)(?: to hear)?)[!.\s]*$"  (re.IGNORECASE)
//   REVISION_MARKER_RE   = r"\b(?:revised|updated|final)\s+(?:chapter\s+)?(?:outline|draft|plan|version)\b"  (re.IGNORECASE)
//   INITIAL_DRAFT_MARKER_RE = r"\b(?:first|initial|original)\s+(?:chapter\s+)?(?:outline|draft|plan|version)\b"  (re.IGNORECASE)
//   OPERATIVE_RE         = r"^\s*(?:please\s+)?(?:amend|analy[sz]e|answer|check|compare|convert|describe|determine|edit|explain|extract|find|identify|list|review|revise|show|summarize|tell|update|verify|write)\b"  (re.IGNORECASE)
//   TURN_FILLER_RE       = r"^\s*(?:acknowledged|noted|received|ok(?:ay)?|sure|thanks|thank you|got it|understood|sounds good|great|perfect|exactly|absolutely|you(?:'re| are) welcome)[.!\s]*$"  (re.IGNORECASE)
//   ASSISTANT_BOILERPLATE_RE = r"^\s*(?:certainly|sure|of course)[.!,:\s]*(?:i(?:'d| will) be happy to)?\s*$|^\s*i hope this helps[.!?\s]*$|^\s*let me know if you (?:have|need)(?: any)? (?:questions|anything(?: else)?)[.!?\s]*$"  (re.IGNORECASE|re.DOTALL)
//   EMBEDDED_USER_FACT_RE = r"(?:^|\n).*?(?P<fact>\d{4}-\d{2}-\d{2}T\d{2}:\d{2}[^\n]*?\s[—-]\s*user:\s*[^\n]+)"  (re.IGNORECASE)
//   FENCE_OPEN_RE        = r"^\s*(`{3,}|~{3,})"
//   MARKDOWN_HEADING_RE  = r"^(?P<marks>#{1,6})\s+\S"
//   BOLD_HEADING_RE      = r"^\s*\*\*[^*\n]{1,120}\*\*\s*:?[ \t]*$"
//   FIELD_LINE_RE        = r"^\s*[A-Za-z][A-Za-z0-9 _./()-]{0,80}:\s*\S"
//   TABLE_SEPARATOR_RE   = r"^\s*\|?\s*:?-{3,}:?\s*(?:\|\s*:?-{3,}:?\s*)+\|?\s*$"
//   DIAGRAM_RE           = r"[─-╿]|(?:--?>|==>|<--?)"
//   POLARITY_ONLY_RE     = r"^\s*(?:yes|no)\b[.!?\s]*$"  (re.IGNORECASE)
//   TRANSFORM_FOLLOWUP_RE = r"\b(?:adapt|convert|make|port|rewrite|translate|turn)\b[^\n]{0,120}\b(?:answer|code|example|function|it|that|this)\b|\b(?:answer|code|example|function|it|that|this)\b[^\n]{0,120}\b(?:adapt|convert|make|port|rewrite|translate|turn)\b"  (re.IGNORECASE)
//   QUANTITY_VALUE_RE    = r"^[€£$]?\d+(?:[.,]\d+)?(?:\s+[A-Za-z%][A-Za-z0-9%._/-]*){0,3}$"
//
// Unicode index unit: code points (Python str indices).

import Foundation

// MARK: - Dispatch table

/// Calls the appropriate finditer function for the named pattern.
///
/// - Parameter name: One of the 26 pattern constant names from
///   distill_plus_converter.py (e.g. "WORD_RE", "DATE_RE").
/// - Parameter scalars: The text to scan.
/// - Returns: All matches in document order.
public func finditer(pattern name: String, in scalars: [Unicode.Scalar]) -> [MatchResult] {
    switch name {
    case "TRAILER_RE":               return trailerREFinditer(scalars)
    case "PIPE_SPLIT_RE":            return pipeSplitREFinditer(scalars)
    case "INLINE_NUMBERED_RE":       return inlineNumberedREFinditer(scalars)
    case "LIST_MARKER_RE":           return listMarkerREFinditer(scalars)
    case "WORD_RE":                  return wordREFinditer(scalars)
    case "NUMBER_RE":                return numberREFinditer(scalars)
    case "DATE_RE":                  return dateREFinditer(scalars)
    case "CAPITALIZED_RE":           return capitalizedREFinditer(scalars)
    case "GREETING_PREFIX_RE":       return greetingPrefixREFinditer(scalars)
    case "GREETING_ONLY_RE":         return greetingOnlyREFinditer(scalars)
    case "DIALOGUE_FILLER_ONLY_RE":  return dialogueFillerOnlyREFinditer(scalars)
    case "REVISION_MARKER_RE":       return revisionMarkerREFinditer(scalars)
    case "INITIAL_DRAFT_MARKER_RE":  return initialDraftMarkerREFinditer(scalars)
    case "OPERATIVE_RE":             return operativeREFinditer(scalars)
    case "TURN_FILLER_RE":           return turnFillerREFinditer(scalars)
    case "ASSISTANT_BOILERPLATE_RE": return assistantBoilerplateREFinditer(scalars)
    case "EMBEDDED_USER_FACT_RE":    return embeddedUserFactREFinditer(scalars)
    case "FENCE_OPEN_RE":            return fenceOpenREFinditer(scalars)
    case "MARKDOWN_HEADING_RE":      return markdownHeadingREFinditer(scalars)
    case "BOLD_HEADING_RE":          return boldHeadingREFinditer(scalars)
    case "FIELD_LINE_RE":            return fieldLineREFinditer(scalars)
    case "TABLE_SEPARATOR_RE":       return tableSeparatorREFinditer(scalars)
    case "DIAGRAM_RE":               return diagramREFinditer(scalars)
    case "POLARITY_ONLY_RE":         return polarityOnlyREFinditer(scalars)
    case "TRANSFORM_FOLLOWUP_RE":    return transformFollowupREFinditer(scalars)
    case "QUANTITY_VALUE_RE":        return quantityValueREFinditer(scalars)
    default:
        preconditionFailure("Unknown pattern: \(name)")
    }
}
