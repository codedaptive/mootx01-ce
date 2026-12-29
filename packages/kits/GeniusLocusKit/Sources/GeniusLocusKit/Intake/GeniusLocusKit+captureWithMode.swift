import CorpusKit
import EideticLib
import Foundation
import MootProductIdentity
import LocusKit
import OSLog
import SubstrateML

public extension GeniusLocusKit {
    // MARK: - capture (mode-aware) — D-A

    /// File a new drawer into the estate addressed by `handle`, then encode it
    /// into the estate's Corpus per `mode` (Dual-Path Intake).
    ///
    /// This is the mode-aware capture verb. It dispatches the same
    /// `Estate.capture` as `capture(_:_:now:)`, then:
    ///
    ///   • `.regular` — enqueues the drawer onto the Corpus's own ingest queue
    ///     The Corpus drain worker ingests it. The write returns
    ///     before encoding completes; callers that need to know encoding
    ///     finished use `awaitEncodeDrain(for:)`.
    ///   • `.impatient` — ingests the drawer into the Corpus inline before
    ///     returning, so the drawer is BM25/vector searchable immediately. No
    ///     queue job is enqueued.
    ///
    /// Encoding is a no-op (and `.regular`/`.impatient` behave identically — both
    /// just store the drawer row) when no Corpus is registered for the estate
    /// (e.g. a `.locusOnly` estate). `capture(_:_:now:)` stores the drawer row only.
    ///
    /// - Parameters:
    ///   - handle: The estate to capture into. Must be open.
    ///   - frame: The capture frame (content, room, lattice anchor, …).
    ///   - mode: `.regular` (enqueue) or `.impatient` (inline encode).
    ///   - now: The caller's capture instant, also used for enqueue writes in
    ///     `.regular` mode. A frame's `captureDate` overrides the row's filed time;
    ///     inline encoding retains that filed date for vector filing.
    /// - Returns: The stored `Drawer`.
    /// - Throws: `GeniusLocusKitError.estateNotOpen` for a stale handle;
    ///   `VerbError` mapped by `remap` on a LocusKit failure, including typed
    ///   discipline refusals; or, in `.impatient` mode, an ingest error or a
    ///   centroid fold error other than a lost race (the drawer row is already
    ///   durably stored). A centroid fold that loses its fenced commit to a
    ///   concurrent fold is retried; if every attempt loses, the drawer is left
    ///   owed a fold to the centroid rebuild and the capture returns normally.
    @discardableResult
    func capture(
        _ handle: EstateHandle,
        _ frame: CaptureFrame,
        mode: WriteMode,
        now: Date
    ) async throws -> Drawer {
        // One-door classification: every capture path funnels through here.
        // When the incoming frame carries the unclassified sentinel "000" AND
        // the content is non-empty, classify via EideticLib before filing so
        // the drawer is lattice-anchored at the moment of capture — regardless
        // of which caller (file_memory, vault import, branch promotion) reached
        // this seam. When the frame already carries an explicit non-sentinel
        // anchor (e.g. vault frontmatter `udc`), preserve it — do not override.
        //
        // EideticLib.lookup(_:contentKind:) delegates to FDC.encodeAnchor
        // (deterministic, network-free, pinned to bundled LatticeLib artifacts)
        // and never records novel tokens; it stops with fatalError if the FDC
        // artifacts did not load. An empty code from the classifier (UNRESOLVED
        // content) leaves the sentinel intact — the drawer files with "000"
        // rather than failing.
        let classifiedFrame: CaptureFrame = {
            guard frame.latticeAnchor.udcCode == Self.unclassifiedSentinel,
                  !frame.content.isEmpty else {
                return frame
            }
            // The content-kind lookup never records novel tokens, so user-memory
            // content does not reach the plaintext pool pipeline. Even a rejected
            // or sensitivity-gated capture (content that fails validation after
            // this point) leaks nothing, because classification runs before the
            // write and records nothing.
            let contentKind: EideticContentKind = frame.kind == .code ? .code : .text
            let anchor = EideticLib.lookup(frame.content, contentKind: contentKind)
            guard !anchor.code.isEmpty else {
                // UNRESOLVED: content could not be classified. Leave sentinel.
                return frame
            }
            var classified = frame
            classified.latticeAnchor = LatticeAnchor(
                udcCode: anchor.code,
                udcFacets: frame.latticeAnchor.udcFacets,
                wikidataQID: anchor.wikidataQID,
                wikidataQidsSecondary: frame.latticeAnchor.wikidataQidsSecondary
            )
            return classified
        }()

        // 1. Store the drawer row through the row-only capture verb, which
        //    also writes the drawer's SSC facts (contract sheet §6) before any
        //    encode reads the column.
        let drawer = try await capture(handle, classifiedFrame, now: now)

        // 2. Encode per mode — only when a Corpus is registered for the estate.
        guard let corpus = corpusKits[handle] else {
            // No semantic lane to feed (e.g. .locusOnly). The drawer row is
            // stored; nothing to ingest. Both modes degrade to row-only.
            return drawer
        }

        switch mode {
        case .impatient:
            // Ingest inline before returning. sourceID = drawer.id (G4).
            // Vector filing uses drawer.filedAt, the source filing date, which
            // can differ from this operation's now for imported captures.
            // The drawer row is already durably stored, so
            // an ingest failure surfaces to the caller without losing content.
            try await ingestDrawerIntoCorpus(handle: handle, drawer: drawer)
            // Impatient skips the encode queue, so it also performs the
            // encode rider's work inline: the room rollup (one capture → one
            // room, O(room) once) and the structural fingerprint lane entry,
            // rather than via the Corpus drain worker's onEncoded callback.
            let estate = try estate(for: handle)
            try await estate.rollupRoomsForDrawers([drawer.id])
            try await writeStructuralFingerprint(
                handle: handle, drawerID: drawer.id, content: drawer.content, now: drawer.filedAt)
            if vectorStores[handle] != nil {
                try await foldCapturedDrawerCentroids(handle, drawerID: drawer.id, now: drawer.filedAt)
            }
        case .regular:
            // Enqueue a Drawer CHANGE REFERENCE — id,
            // revision, digest — never the text. The engine's drain worker
            // resolves the CURRENT content by ID through the LocusKit-backed
            // adapter at work time, then fires onEncoded → room rollup. Hint
            // drawers (AI_Charter_Hint room) are normal drawers and flow
            // through the same path.
            guard !drawer.content.isEmpty else { return drawer }
            try await corpus.enqueueChange(
                .upsert(
                    id: drawer.id,
                    revision: 1,
                    digest: CorpusContentDigest.digest(drawer.content)),
                cursor: nil,
                writeInstant: now
            )
        }
        return drawer
    }
}
