#if os(macOS)
import Foundation
import GeniusLocusKit
import Testing
@testable import mootx01

@Suite("Held estate identity")
struct HeldDatabaseTests {
    private typealias Identity = ServeMounts.HeldEstates.Identity
    private typealias FileKey = ServeMounts.HeldEstates.FileKey

    private let heldRecord = EstateRecord(name: "held", directory: URL(fileURLWithPath: "/held"))
    private let mountRecord = EstateRecord(name: "mount", directory: URL(fileURLWithPath: "/mount"))
    private let baseFile = FileKey(resolvedPath: "/resolved/one", device: 7, inode: 11)

    private func set(_ held: Identity, _ mount: Identity) -> ServeMounts.HeldEstates {
        let identities = ["held": held, "mount": mount]
        return ServeMounts.HeldEstates(identify: { record in
            guard let identity = identities[record.name] else { preconditionFailure("Unexpected record") }
            return identity
        })
    }

    @Test func anEmptyHeldSetDoesNotRefuseAnEstate() {
        let held = set(.init(directory: "/key/held", file: baseFile),
                       .init(directory: "/key/held", file: baseFile))
        #expect(held.repeatReason(of: mountRecord) == nil)
    }

    @Test func aMatchingDirectoryUsesTheMountsOwnPath() {
        var held = set(.init(directory: "/key/shared", file: nil),
                       .init(directory: "/key/shared", file: nil))
        held.hold(heldRecord)
        #expect(held.repeatReason(of: mountRecord) == "the estate directory /mount is already served; an estate is served once")
    }

    @Test func matchingResolvedFilePathsAreRefused() {
        var held = set(.init(directory: "/key/held", file: baseFile),
                       .init(directory: "/key/mount", file: .init(resolvedPath: "/resolved/one", device: 8, inode: 12)))
        held.hold(heldRecord)
        #expect(held.repeatReason(of: mountRecord) == "the estate file /mount/estate.sqlite is already served; an estate is served once")
    }

    @Test func matchingDeviceAndInodeAreRefused() {
        var held = set(.init(directory: "/key/held", file: baseFile),
                       .init(directory: "/key/mount", file: .init(resolvedPath: "/resolved/two", device: 7, inode: 11)))
        held.hold(heldRecord)
        #expect(held.repeatReason(of: mountRecord) == "the estate file /mount/estate.sqlite is already served; an estate is served once")
    }

    @Test func differentInodesOnTheSameDeviceAreNotRefused() {
        var held = set(.init(directory: "/key/held", file: baseFile),
                       .init(directory: "/key/mount", file: .init(resolvedPath: "/resolved/two", device: 7, inode: 12)))
        held.hold(heldRecord)
        #expect(held.repeatReason(of: mountRecord) == nil)
    }

    @Test func directoryTakesPrecedenceWhenDirectoryAndFileMatch() {
        var held = set(.init(directory: "/key/shared", file: baseFile),
                       .init(directory: "/key/shared", file: baseFile))
        held.hold(heldRecord)
        #expect(held.repeatReason(of: mountRecord) == "the estate directory /mount is already served; an estate is served once")
    }

    @Test func aHeldEstateWithoutAFileDoesNotRefuseAFile() {
        var held = set(.init(directory: "/key/held", file: nil),
                       .init(directory: "/key/mount", file: baseFile))
        held.hold(heldRecord)
        #expect(held.repeatReason(of: mountRecord) == nil)
    }

    @Test func aMountWithoutAFileDoesNotRepeatAFile() {
        var held = set(.init(directory: "/key/held", file: baseFile),
                       .init(directory: "/key/mount", file: nil))
        held.hold(heldRecord)
        #expect(held.repeatReason(of: mountRecord) == nil)
    }

    @Test func fileIdentityUsesResolvedPathOrBothDeviceAndInode() {
        let cases: [(FileKey, Bool)] = [
            (.init(resolvedPath: "/resolved/one", device: 7, inode: 11), true),
            (.init(resolvedPath: "/resolved/one", device: 8, inode: 12), true),
            (.init(resolvedPath: "/resolved/two", device: 7, inode: 11), true),
            (.init(resolvedPath: "/resolved/two", device: 7, inode: 12), false),
            (.init(resolvedPath: "/resolved/two", device: 8, inode: 11), false),
            (.init(resolvedPath: "/resolved/two", device: 8, inode: 12), false),
        ]
        for (other, expected) in cases {
            #expect(baseFile.namesSameFile(as: other) == expected)
            #expect(other.namesSameFile(as: baseFile) == expected)
        }
    }
}
#endif
