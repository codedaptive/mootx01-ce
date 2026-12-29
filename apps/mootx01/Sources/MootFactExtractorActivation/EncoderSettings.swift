import CorpusKit
import Foundation
import GeniusLocusKit

/// The estate's `encoder` settings (`compute_unit`, `bulk_compute_unit`;
/// GeniusLocusKit `EncoderComputeUnits`), installed on the kit before an
/// estate opens so its encoders load on the units an operator chose. A
/// setting the read refuses keeps both lanes on the Neural Engine and is
/// printed on stderr, so the refusal is never silent.
public enum EncoderSettings {
    /// Read `settingsDirectory/config.json` and install the units on `kit`.
    public static func install(on kit: GeniusLocusKit, settingsDirectory: URL) async {
        do {
            await kit.setEncoderComputeUnits(try EncoderComputeUnits.read(settingsDirectory: settingsDirectory))
        } catch {
            FileHandle.standardError.write(Data("mootx01 encoder: \(error); both lanes stay on neural-engine\n".utf8))
            await kit.setEncoderComputeUnits(.default)
        }
    }

    /// The bulk lanes' unit in `settingsDirectory/config.json`, for a bulk
    /// encoder built outside the kit (`upgrade --backfill-only`); a refused
    /// setting prints on stderr and keeps the Neural Engine.
    public static func bulkUnit(settingsDirectory: URL) -> ComputePlacement.Unit {
        do {
            return try EncoderComputeUnits.read(settingsDirectory: settingsDirectory).bulk
        } catch {
            FileHandle.standardError.write(Data("mootx01 encoder: \(error); both lanes stay on neural-engine\n".utf8))
            return .neuralEngine
        }
    }

    /// The settings directory of `record`: the estate's own directory, or the
    /// product configuration directory for a registered estate.
    public static func settingsDirectory(of record: EstateRecord) -> URL {
        record.kind == .registered ? EstateCatalog.configurationDirectory : record.directory
    }
}
