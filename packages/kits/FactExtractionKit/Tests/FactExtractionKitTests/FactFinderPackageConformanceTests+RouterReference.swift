import Foundation
import Testing
import FactExtractionKit
@testable import FactExtractionKitProviders

extension FactFinderPackageConformanceTests {
    /// Router parity against an export's reference, no model run: the package
    /// beside the reference (`coreai/`) loads through the product reader, and
    /// each finder's router (config, threshold mode, ceiling as loaded) routes
    /// every reference span's probabilities; the send list, order included,
    /// must be the lab's. The reference holds no bins, so the bins checked are
    /// the rule for a finder with one variant: bins 1 and 3 empty. Every
    /// difference is printed with the record id, the expected and the routed
    /// list, then the per-finder candidate, send and bin counts. The
    /// reference is decoded with `JSONDecoder`, which rounds every float
    /// literal correctly, as serde_json does. Rust:
    /// `the_router_matches_the_export_reference`.
    @Test("the package's router sends exactly the reference's send lists",
          .enabled(if: Self.routerReference != nil, "set KGF_ROUTER_REFERENCE to a finder export's router/router_reference.json"))
    func theRouterMatchesTheExportReference() throws {
        let url = try #require(Self.routerReference)
        let package = try FactFinderPackage(directory: url.deletingLastPathComponent().appendingPathComponent("coreai"),
                                            runtime: "gliclass-coreai")
        let reference = try JSONDecoder().decode(RouterReference.self, from: Data(contentsOf: url))
        var failures: [String] = []
        for finder in package.finders {
            var candidates = 0, sent = 0, bins = [0, 0, 0]
            for span in reference.spans {
                let group = try #require(span.groups[finder.name], "\(span.rowID) has no \(finder.name) group")
                let record = FactFinderRouter.recordBytes(probabilities: group.probabilities.mapValues { [$0] }, group: finder.router)
                let output = FactFinderRouter.route(bytes: record.bytes, trustedSpans: record.trustedSpans, group: finder.router,
                                                    mode: package.router.mode, ceiling: package.router.ceiling)
                let routed = output.send.map(\.template)
                if routed != group.send {
                    failures.append("\(span.rowID)#\(span.spanIndex) \(finder.name): expected \(group.send), got \(routed)")
                }
                candidates += finder.router.templates.count
                sent += routed.count
                for item in output.send { bins[item.bin - 1] += 1 }
                // Each sent template is in exactly one bin's bitmap.
                #expect(output.bitmaps.map(\.nonzeroBitCount).reduce(0, +) == output.send.count)
            }
            if finder.router.variants.count == 1 {
                #expect(bins[0] == 0 && bins[2] == 0, "\(finder.name): one variant routes bin 2 only")
            }
            print("router-reference \(finder.name): spans=\(reference.spans.count) candidates=\(candidates) sent=\(sent) "
                + "bin1=\(bins[0]) bin2=\(bins[1]) bin3=\(bins[2]) mode=\(package.router.mode.rawValue) ceiling=\(package.router.ceiling)")
        }
        for failure in failures { print("router-reference FAIL \(failure)") }
        print("router-reference failures=\(failures.count)")
        #expect(failures.isEmpty)
    }
}
