// EstateCatalogTests+Mounted.swift
// EstateCatalogTests: the mounted-estate list (suite declared in EstateCatalogTests.swift).

import Foundation
import MootProductIdentity
import Testing
@testable import GeniusLocusKit
@_spi(Testing) import GeniusLocusKit

extension EstateCatalogTests {
    @Test func mountedRoundTripsAndAnEmptyListLeavesTheFileUnchanged() throws {
        try withConfiguration { data in
            var catalog = try EstateCatalog.create()
            try catalog.register(name: "research", directory: data.appendingPathComponent("databases/research", isDirectory: true))
            try catalog.register(name: "lab", directory: data.appendingPathComponent("databases/lab", isDirectory: true))
            let unmountedBytes = try Data(contentsOf: EstateCatalog.catalogURL)
            #expect(!String(decoding: unmountedBytes, as: UTF8.self).contains("mounted"))
            #expect(try file(data).mounted == nil)

            try catalog.mount(name: "lab")
            try catalog.mount(name: "research")
            try catalog.mount(name: "lab")                                   // already mounted: no repeat
            try catalog.mount(name: "default")                               // the default is never stored
            #expect(catalog.mounted == ["default", "lab", "research"])
            #expect(catalog.isMounted(name: "lab") && catalog.isMounted(name: "default"))
            #expect(try file(data).mounted == ["lab", "research"])
            let reloaded = try EstateCatalog.load()
            #expect(reloaded == catalog)
            #expect(reloaded.mounted == ["default", "lab", "research"])

            try catalog.unmount(name: "lab")
            try catalog.unmount(name: "research")
            try catalog.unmount(name: "research")                            // not mounted: nothing to do
            #expect(catalog.mounted == ["default"])
            #expect(!catalog.isMounted(name: "research"))
            #expect(try Data(contentsOf: EstateCatalog.catalogURL) == unmountedBytes)
        }
    }

    @Test func anOldCatalogReadsAsDefaultOnly() throws {
        try withConfiguration { data in
            try writeCatalog(data, mounted: nil)
            let catalog = try EstateCatalog.load()
            #expect(catalog.mounted == ["default"])
            #expect(catalog.isMounted(name: "default"))
            #expect(!catalog.isMounted(name: "research"))
        }
    }

    @Test func theDefaultStaysMountedWhenTheListLeavesItOut() throws {
        try withConfiguration { data in
            try writeCatalog(data, mounted: #"["research"]"#)
            #expect(try EstateCatalog.load().mounted == ["default", "research"])
            // A list that names the default reads the same: the default first, once.
            try writeCatalog(data, mounted: #"["research", "default"]"#)
            #expect(try EstateCatalog.load().mounted == ["default", "research"])
            // The default is whichever record is first: a selection puts it at the head.
            let selected = try EstateCatalog.open(selecting: "research")
            #expect(selected.mounted == ["research", "default"])
        }
    }

    @Test func unmountingTheDefaultAndMountingAStrangerAreRefused() throws {
        try withConfiguration { data in
            var catalog = try EstateCatalog.create()
            try catalog.register(name: "research", directory: data.appendingPathComponent("databases/research", isDirectory: true))
            let before = try Data(contentsOf: EstateCatalog.catalogURL)
            #expect(throws: EstateCatalogError.cannotUnmountDefault("default")) { try catalog.unmount(name: "default") }
            #expect(throws: EstateCatalogError.unknownName("ghost")) { try catalog.mount(name: "ghost") }
            #expect(throws: EstateCatalogError.unknownName("ghost")) { try catalog.unmount(name: "ghost") }
            // A transient record is attached for one invocation and is never mountable.
            var attached = try EstateCatalog.open(selecting: data.appendingPathComponent("elsewhere/scratch7").path)
            #expect(attached.active.kind == .transient)
            #expect(throws: EstateCatalogError.cannotUnmountDefault("scratch7")) { try attached.unmount(name: "scratch7") }
            #expect(throws: EstateCatalogError.unknownName("scratch7")) { try attached.mount(name: "scratch7") }
            // A transient head named like a registered estate stands in for that
            // name for the invocation: the list is keyed by name.
            var shadowed = try EstateCatalog.open(selecting: data.appendingPathComponent("elsewhere/research").path)
            #expect(shadowed.active.kind == .transient && shadowed.mounted == ["research"])
            #expect(throws: EstateCatalogError.cannotUnmountDefault("research")) { try shadowed.unmount(name: "research") }
            #expect(catalog.mounted == ["default"])
            #expect(try Data(contentsOf: EstateCatalog.catalogURL) == before)
            #expect(EstateCatalogError.cannotUnmountDefault("default").description
                == "'default' is the default estate and is always mounted; it cannot be unmounted")
        }
    }

    @Test func loadRefusesUnknownOrRepeatedMountedNames() throws {
        try withConfiguration { data in
            for bad in [#"["ghost"]"#, #"["research", "research"]"#, #"["default", "default"]"#] {
                try writeCatalog(data, mounted: bad)
                var thrown: EstateCatalogError?
                do { _ = try EstateCatalog.load() } catch let e as EstateCatalogError { thrown = e }
                guard case .unreadableCatalog? = thrown else { Issue.record("\(bad): \(String(describing: thrown))"); continue }
            }
        }
    }

    @Test func renameAndRemoveKeepTheMountedListConsistent() throws {
        try withConfiguration { data in
            var catalog = try EstateCatalog.create()
            try catalog.register(name: "research", directory: data.appendingPathComponent("databases/research", isDirectory: true))
            try catalog.register(name: "lab", directory: data.appendingPathComponent("databases/lab", isDirectory: true))
            try catalog.mount(name: "research")
            try catalog.mount(name: "lab")

            try catalog.rename("research", to: "papers")
            #expect(catalog.mounted == ["default", "papers", "lab"])
            #expect(try file(data).mounted == ["papers", "lab"])
            #expect(try EstateCatalog.load() == catalog)

            try catalog.remove(name: "papers")
            #expect(catalog.mounted == ["default", "lab"])
            #expect(try file(data).mounted == ["lab"])

            // Activate leaves the stored list unchanged: the new default heads the
            // list and the old default is mounted only if the list names it.
            try catalog.activate(name: "lab")
            #expect(try file(data).mounted == ["lab"])
            #expect(catalog.mounted == ["lab"])
            #expect(!catalog.isMounted(name: "default"))
            #expect(try EstateCatalog.load() == catalog)

            // Removing the last stored name leaves the key out of the file again.
            try catalog.activate(name: "default")
            try catalog.remove(name: "lab")
            #expect(try file(data).mounted == nil)
            #expect(catalog.mounted == ["default"])
        }
    }
}
