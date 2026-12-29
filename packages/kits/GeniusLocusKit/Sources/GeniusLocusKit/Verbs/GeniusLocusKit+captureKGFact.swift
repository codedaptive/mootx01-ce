import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import CryptoKit
import CorpusKit
import EngramLib
import FactExtractionKit
import LocusKit
import PersistenceKit
import SynapseKit
import SubstrateTypes

public extension GeniusLocusKit {
    // MARK: - captureKGFact

    /// File a KGFact triple into the estate addressed by `handle`.
    ///
    /// `sourceDrawerID` is the drawer this fact was extracted from; pass `""`
    /// for freestanding facts not anchored to a specific drawer (the MCP
    /// interface convention for agent-asserted triples). `DrawerStore.addKGFact`
    /// accepts `""` as an unanchored sentinel.
    ///
    /// `now` is the capture instant. Always pass `Date()` at non-test call sites;
    /// the parameter exists to keep the method deterministic under test, matching
    /// the fleet "pass now as a parameter" discipline.
    ///
    /// Fact vectors: once the row is stored, and when the estate has a
    /// registered span encoder and vector store, the fact's two span vectors
    /// (subject half, body half; `Brain/GeniusLocusKit+encodeFactVectors.swift`) are encoded and
    /// written and its bit 14 (`factVectorsIndexed`) set. With no encoder, or
    /// when encoding fails, the fact still files and owes its vectors, which
    /// the span-encode duty pays; filing never fails because of vectors. The
    /// returned value is the row as inserted, bit 14 clear: the indexing
    /// state is derived data read from the store (`getKGFact`).
    ///
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if `handle` is stale, and
    ///   when the estate closes (or closes and reopens) during the call: before
    ///   the insert nothing is filed; during the insert the row stays, owing
    ///   its vectors.
    func captureKGFact(
        _ handle: EstateHandle,
        id: String = UUID().uuidString,
        subject: String,
        predicate: String,
        object: String,
        sourceDrawerID: String = "",
        addedBy: String = "",
        foreignSourceKey: String = "",
        foreignRecordID: String = "",
        extraction: KGFactExtractionMetadata = .empty,
        now: Date
    ) async throws -> KGFact {
        let openGeneration = derivedRebuildGenerations[handle] // read before any await
        let store: DrawerStore
        do {
            store = try await ensureKGStore(for: handle, now: now)
        } catch {
            throw remap(verb: "captureKGFact", estateID: handle.estateUUID.uuidString, error: error)
        }
        // A fact drawn from a drawer is as sensitive as the drawer it came
        // from, so it inherits that drawer's adjective and provenance bitmaps
        // verbatim. Loading by id deliberately bypasses the recall sensitivity
        // ceiling: the bitmaps are being copied onto the fact, not disclosed,
        // and a Restricted/Secret source is exactly the case that must be
        // carried through. An unresolvable anchor fails the write rather than
        // filing at the Normal default — that default would disclose material
        // the source drawer restricts.
        var adjectiveBitmap: Int64 = 0
        var provenanceBitmap: Int64 = 0
        if !sourceDrawerID.isEmpty {
            let estate = try estate(for: handle)
            let sources: [Drawer]
            do {
                sources = try await estate.getDrawers(
                    ids: [sourceDrawerID],
                    hydrationLevel: .structured)
            } catch let error as LocusKitError {
                throw remap(verb: "captureKGFact", estateID: handle.estateUUID.uuidString, error: error)
            } catch let error as StorageError {
                throw remap(verb: "captureKGFact", estateID: handle.estateUUID.uuidString, error: error)
            }
            guard let source = sources.first else {
                throw GeniusLocusKitError.sourceDrawerNotFound(drawerID: sourceDrawerID)
            }
            adjectiveBitmap = source.adjectiveBitmap
            provenanceBitmap = source.provenance
        }
        let fact = KGFact(
            id: id,
            subject: subject,
            predicate: predicate,
            object: object,
            sourceDrawerID: sourceDrawerID,
            addedBy: addedBy,
            foreignSourceKey: foreignSourceKey,
            foreignRecordID: foreignRecordID,
            evidenceQuote: extraction.evidenceQuote,
            evidenceStart: extraction.evidenceStart,
            evidenceEnd: extraction.evidenceEnd,
            evidenceStartUTF8Byte: extraction.evidenceStartUTF8Byte,
            evidenceEndUTF8Byte: extraction.evidenceEndUTF8Byte,
            sourceDigest: extraction.sourceDigest,
            extractorProviderID: extraction.extractorProviderID,
            extractorModelID: extraction.extractorModelID,
            extractorModelVersion: extraction.extractorModelVersion,
            extractionSchemaVersion: extraction.extractionSchemaVersion,
            searchProjection: extraction.searchProjection,
            searchProjectionVersion: extraction.searchProjectionVersion,
            adjectiveBitmap: adjectiveBitmap,
            // Bit 14 is derived vector-index state, never caller input: the
            // store masks it off the insert, and the returned value says so.
            operationalBitmap: extraction.operationalBitmap & ~KGFact.factVectorsIndexedFlag,
            provenanceBitmap: provenanceBitmap,
            templateBitmap: extraction.templateBitmap,
            filedAt: now
        )
        // A close, or a close and reopen, during the store and source-drawer
        // reads above: file nothing into the estate's earlier open.
        guard isStillOpen(handle, since: openGeneration) else {
            throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
        }
        do {
            try await store.addKGFact(fact)
        } catch let error as LocusKitError {
            throw remap(verb: "captureKGFact", estateID: handle.estateUUID.uuidString, error: error)
        } catch let error as StorageError {
            throw remap(verb: "captureKGFact", estateID: handle.estateUUID.uuidString, error: error)
        }
        guard isStillOpen(handle, since: openGeneration) else {
            throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
        }
        dutyBatchRan(.spanEncode, in: handle)
        do {
            try await noteFactsPublished(in: handle)
        } catch {
            throw remap(verb: "captureKGFact", estateID: handle.estateUUID.uuidString, error: error)
        }
        await writeFactVectorsInline(handle, fact: fact, now: now)
        return fact
    }
}
