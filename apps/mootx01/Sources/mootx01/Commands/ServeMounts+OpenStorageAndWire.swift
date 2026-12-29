// ServeMounts+OpenStorageAndWire.swift
//
// ServeMounts.openStorageAndWire: one mount's open steps, from the new-estate test to its marker.

#if os(macOS)
import Foundation
import ArgumentParser
import AriaMCP
import AriaResident
import GeniusLocusKit
import LocusKit
import MootEstateOpen
import MootInstallerCore
import MootProductIdentity
import PersistenceKit
import os

extension ServeMounts {
    /// The open steps of `open`, from the new-estate test to the mount's marker. Whatever
    /// throws, the storage this call opened is closed before the error is rethrown.
    /// `afterCreate` runs right after a first run's `Estate.create` returns
    /// (`ServeCommand.openAndWire`); `now` is the instant that create stamps.
    static func openStorageAndWire(
        _ prepared: Prepared,
        kit: GeniusLocusKit,
        owner: OwnerCredentials,
        residency: ServeResidency,
        port: UInt16,
        rawArguments: [String],
        now: Date,
        afterCreate: () -> Void
    ) async throws -> EstateMount {
        let record = prepared.record
        databaseHeaderReadProbe?(record.databaseURL)
        // Read before the storage opens: the open creates the file, so a test made after it
        // would call every new mount an existing estate. The token is minted from the same
        // path, right before the open.
        let isFirstRun = ServeCommand.isNewEstate(record)
        let newDatabase = try isFirstRun ? ServeCommand.mintNewEstateDatabase(for: record) : nil
        let storage = try ServeCommand.openSQLiteStorage(
            for: record, encryption: prepared.encryption, residency: residency)
        if !isFirstRun {
            do {
                try await ServeCommand.requireCurrentEstateFormat(storage: storage, estate: record)
            } catch {
                await storage.close()
                throw error
            }
        }
        let registered = record.kind == .registered
        // A registered estate's identity key lives in the Keychain, which is what a nil key
        // store selects (the override is nil outside tests); a transient one keeps its
        // identity in memory.
        let identityKeyStore: (any EstateIdentityKeyStore)? =
            registered ? registeredIdentityKeyStoreOverride : InMemoryEstateIdentityKeyStore()
        let handle: EstateHandle
        do {
            handle = try await ServeCommand.openAndWire(
                kit: kit, estate: record, storage: storage, owner: owner,
                identityKeyStore: identityKeyStore, registered: registered,
                newDatabase: newDatabase, posture: .live, encryption: prepared.encryption,
                declaration: prepared.declaration, now: now, afterCreate: afterCreate)
        } catch {
            // `openAndWire` closes the estate in the kit when a step after `kit.open` throws,
            // which also closes this storage; closing it again is harmless. Before `kit.open`
            // admits the estate (a create failure, or the kit's refusal of an estate it already
            // holds) only this close releases the connection.
            await storage.close()
            throw error
        }
        // The marker holds what the served estate's marker holds: this process and the port
        // it bound. A reader of this estate's directory is sent to the right daemon.
        let marker = EstatePIDMarker(
            url: record.pidURL, contents: ResidentMarker.current(port: port).fileText)
        return EstateMount(
            handle: handle, marker: marker,
            provenance: runtimeProvenance(
                name: record.name, recorded: prepared.recorded, rawArguments: rawArguments))
    }
}

#endif
