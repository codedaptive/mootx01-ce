import Foundation
import AriaMCPWire
import ServingLib

// MARK: - Section assembly (shared by all four builders)

extension ReviewBuilder {

    /// Call one surface and turn its response into a section.
    ///
    /// The single funnel every section goes through, so refusal handling and
    /// empty-notice wording are identical across all four reviews:
    ///  - refusal (`isError`) ⇒ empty items, notice = the substrate's message
    ///  - parsed nothing ⇒ empty items, notice = the response's first line, which
    ///    is the surface's own summary ("Computed 0 theme-weather rows.")
    ///  - parsed items but `keep` rejected them all ⇒ empty items, notice naming
    ///    both the response count and the criterion nothing met, so "the surface
    ///    is quiet" is never confused with "the surface answered, none qualified"
    ///  - parsed something that `keep` accepted ⇒ items, no notice
    ///
    /// - Parameters:
    ///   - keep: per-item predicate applied after parsing (window clipping,
    ///     status or sign filters). Default keeps everything.
    ///   - keepDescription: what `keep` selects, for the all-filtered notice.
    func section(
        id: String,
        title: String,
        surface: ReviewSurface,
        arguments: [String: JSONValue],
        reader: any ReviewSurfaceReading,
        keep: (ReviewItem) -> Bool = { _ in true },
        keepDescription: String? = nil,
        parseResponse: (ReviewToolResponse, ReviewProvenanceContext) -> [ReviewItem]
    ) async -> ReviewSection {
        let response = await reader.call(surface, arguments: arguments)
        return self.section(
            id: id, title: title, surface: surface, arguments: arguments,
            response: response, keep: keep, keepDescription: keepDescription,
            parseResponse: parseResponse)
    }

    /// Build a section from a response that has ALREADY been fetched.
    ///
    /// Exists so one response can feed more than one section: the weekly review
    /// reads `moot_lens_contradiction` once: tunnels feed "contradicted", while
    /// conflicting groups feed "retire-ready" after bounded fact-id resolution.
    /// This avoids paying for the lens's tunnel walk and KG scan a second time.
    func section(
        id: String,
        title: String,
        surface: ReviewSurface,
        arguments: [String: JSONValue],
        response: ReviewToolResponse,
        keep: (ReviewItem) -> Bool = { _ in true },
        keepDescription: String? = nil,
        parseResponse: (ReviewToolResponse, ReviewProvenanceContext) -> [ReviewItem]
    ) -> ReviewSection {
        let context = ReviewProvenanceContext(
            surface: surface,
            arguments: ReviewProvenance.renderArguments(arguments))
        guard !response.isError else {
            return ReviewSection(
                id: id, title: title, items: [],
                notice: Self.refusalNotice(surface: surface, text: response.text))
        }
        let parsed = parseResponse(response, context)
        guard !parsed.isEmpty else {
            return ReviewSection(
                id: id, title: title, items: [],
                notice: Self.emptyNotice(surface: surface, text: response.text))
        }
        let items = parsed.filter(keep)
        guard !items.isEmpty else {
            let base = Self.emptyNotice(surface: surface, text: response.text)
            let criterion = keepDescription.map { " — none \($0)" } ?? ""
            return ReviewSection(id: id, title: title, items: [], notice: base + criterion)
        }
        return ReviewSection(id: id, title: title, items: items, notice: nil)
    }

    /// A section for a facet no existing read-only surface can answer. Named
    /// explicitly rather than silently omitted, and never filled with a plausible
    /// substitute — a consumer must be able to tell "nothing to report" from
    /// "nothing can be reported yet".
    func gapSection(id: String, title: String, gap: String) -> ReviewSection {
        ReviewSection(id: id, title: title, items: [], notice: gap)
    }

    /// Notice text for a refused surface: name the tool, then quote the reason.
    static func refusalNotice(surface: ReviewSurface, text: String) -> String {
        let reason = text.trimmingCharacters(in: .whitespacesAndNewlines)
        return reason.isEmpty
            ? "\(surface.rawValue) refused the call and gave no reason."
            : "\(surface.rawValue): \(reason)"
    }

    /// Notice text for a surface that answered but yielded no items. The first
    /// response line is the surface's own summary ("Found 0 keystones."), which
    /// is the most honest thing to show.
    static func emptyNotice(surface: ReviewSurface, text: String) -> String {
        let firstLine = text
            .split(separator: "\n", maxSplits: 1, omittingEmptySubsequences: false)
            .first
            .map { $0.trimmingCharacters(in: .whitespaces) } ?? ""
        return firstLine.isEmpty
            ? "\(surface.rawValue) returned nothing."
            : "\(surface.rawValue): \(firstLine)"
    }
}
