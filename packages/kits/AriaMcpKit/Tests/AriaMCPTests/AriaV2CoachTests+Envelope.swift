// AriaV2CoachTests+Envelope.swift: AriaV2Envelope hint ordering before the coaching block, and the hint surviving the 512-scalar clamp.

import Foundation
import Testing
@testable import AriaMCP

extension AriaV2CoachTests {
    // -----------------------------------------------------------------------
    // Ordering: hint line appears BEFORE the coaching block in content[0].text
    //
    // Tests AriaV2Envelope directly: apply a hint to a base result, then apply
    // a coaching block. Verify the positions in the resulting text.
    // -----------------------------------------------------------------------

    @Test
    func hintPrecedesCoachingBlockInText() {
        let base = successResult(text: "operation result")
        let hintText = "Use a shorter query for better results."
        let coachBlock = "--- coaching block ---"

        // Hint applied first, then coaching block (the order the dispatcher uses).
        let withHint = AriaV2Envelope.applyHint(hintText, to: base)
        let withBoth = AriaV2Envelope.applyCoachingBlock(coachBlock, to: withHint)

        guard case .object(let env) = withBoth,
              case .array(let content) = env["content"],
              let first = content.first,
              case .object(let item) = first,
              case .string(let text) = item["text"] else {
            Issue.record("Could not extract content[0].text from result")
            return
        }

        let hintLine = "hint: " + hintText
        guard let hintPos = text.range(of: hintLine),
              let blockPos = text.range(of: coachBlock) else {
            Issue.record("Expected both hint and coaching block in text; text was: \(text)")
            return
        }
        #expect(
            hintPos.lowerBound < blockPos.lowerBound,
            "Hint line must precede the coaching block; text: \(text)"
        )
    }

    // -----------------------------------------------------------------------
    // 512-scalar clamp boundary
    //
    // A body longer than 512 Unicode scalars is clamped by AriaV2Envelope.success.
    // A hint appended afterward survives UNCLAMPED. Test the two functions
    // in sequence to verify the invariant.
    // -----------------------------------------------------------------------

    @Test
    func bodyClampedHintSurvivesUnclamped() {
        // Construct a 513-scalar body and compact it.
        let longBody = String(repeating: "a", count: 513)
        let clamped = AriaV2Envelope.compactText(longBody)
        #expect(clamped.unicodeScalars.count == 512, "compactText must clamp to exactly 512 scalars")

        // Build a result with the already-clamped text.
        let base = successResult(text: clamped)
        let hintText = "hint text that survives the clamp"
        let withHint = AriaV2Envelope.applyHint(hintText, to: base)

        guard case .object(let env) = withHint,
              case .array(let content) = env["content"],
              let first = content.first,
              case .object(let item) = first,
              case .string(let text) = item["text"] else {
            Issue.record("Could not extract content[0].text")
            return
        }

        // The combined text must exceed 512 scalars (because the hint is appended
        // after the 512-scalar body) and must contain the full hint line.
        #expect(
            text.unicodeScalars.count > 512,
            "Combined text must exceed 512 scalars after hint is appended"
        )
        #expect(
            text.contains("hint: " + hintText),
            "Full hint line must survive unclamped; text: \(text)"
        )
        // structuredContent["hint"] must also be set.
        if case .object(let sc) = env["structuredContent"],
           case .string(let hintField) = sc["hint"] {
            #expect(hintField == hintText, "structuredContent[\"hint\"] must equal the hint text")
        } else {
            Issue.record("structuredContent[\"hint\"] is missing")
        }
    }
}
