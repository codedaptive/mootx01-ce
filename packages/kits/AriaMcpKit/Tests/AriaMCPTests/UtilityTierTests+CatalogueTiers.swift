// UtilityTierTests+CatalogueTiers.swift: moot_list_lenses and moot_list_recipes terse
// and verbose tiers, their advertised outputSchema, and lens-row parity with the catalog.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
@testable import SynapseKit
@testable import AriaMCP
import AriaMCPTestSupport
import ServingLib

extension UtilityTierTests {

    // MARK: - outputSchema-conformance gate

    /// Validates a LIVE `moot_list_lenses` response against the `outputSchema`
    /// that the operation itself advertises in the registry, in both terse and
    /// verbose modes.
    ///
    /// The schema is taken from the registry (not hard-coded) so the test tracks
    /// the contract instead of duplicating it.
    ///
    /// What this catches: terse rows must declare `required: ["name","description"]`
    /// (not `input_schema`), and all four properties must be declared so verbose
    /// rows (which include `output_schema`) pass additionalProperties.
    @Test
    func listLensesResponseConformsToAdvertisedOutputSchema() async throws {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(
            storage: storage, owner: OwnerCredentials(ownerIdentifier: "schema-gate"), now: Self.fixtureCaptureInstant)
        let handle = try await kit.open(
            storage: storage,
            owner: OwnerCredentials(ownerIdentifier: "schema-gate"),
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Self.fixtureCaptureInstant)
        defer { Task { try? await kit.close(handle) } }
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        // Take the outputSchema from the registry — never hard-code a copy.
        let registry = AriaV2SelectedCatalog.registry(environment: [:])
        let op = try #require(
            registry.operations.first(where: { $0.publicName == "moot_list_lenses" }),
            "moot_list_lenses must be in the registry")
        let schemaValue = op.projection.outputSchema

        // The declared outputSchema describes the whole structuredContent
        // envelope (surface_version, tool, data, meta), not the data payload
        // alone, so the envelope is what gets validated against it.
        let terseEnvelope = try #require(
            (try await dispatcher.dispatch(
                name: "moot_list_lenses", arguments: .object([:])))
                .objectValue?["structuredContent"])
        validateJSONSchema(terseEnvelope, schema: schemaValue, path: "terse")

        let verboseEnvelope = try #require(
            (try await dispatcher.dispatch(
                name: "moot_list_lenses", arguments: .object(["verbose": .bool(true)])))
                .objectValue?["structuredContent"])
        validateJSONSchema(verboseEnvelope, schema: schemaValue, path: "verbose")
    }

    // MARK: - list_lenses terse/verbose

    @Test
    func listLensesTerseDefaultAndVerbose() async throws {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(
            storage: storage, owner: OwnerCredentials(ownerIdentifier: "catalogue"), now: Self.fixtureCaptureInstant)
        let handle = try await kit.open(
            storage: storage,
            owner: OwnerCredentials(ownerIdentifier: "catalogue"),
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Self.fixtureCaptureInstant)
        defer { Task { try? await kit.close(handle) } }
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        let terseResult = try await dispatcher.dispatch(
            name: "moot_list_lenses", arguments: .object([:]))
        let terse = text(of: terseResult)
        #expect(terse.contains("cognition tools"))
        #expect(terse.contains("(terse — pass verbose:true"))
        #expect(!terse.contains("Required: "),
                "terse mode must not include the required-args blocks")

        let verboseResult = try await dispatcher.dispatch(
            name: "moot_list_lenses", arguments: .object(["verbose": .bool(true)]))
        let verbose = text(of: verboseResult)
        // Required args are machine-readable JSON in input_schema["required"]: the
        // verbose row carries input_schema, the terse row omits it entirely.
        let verboseFirstTool = data(of: verboseResult)?["tools"]?.arrayValue?.first?.objectValue
        let terseFirstTool = data(of: terseResult)?["tools"]?.arrayValue?.first?.objectValue
        #expect(verboseFirstTool?["input_schema"] != nil,
                "verbose mode must carry input_schema (the required array lives inside it)")
        #expect(terseFirstTool?["input_schema"] == nil,
                "terse mode must omit input_schema")
        #expect(verbose.count > terse.count,
                "verbose must be larger than terse (terse \(terse.count) vs verbose \(verbose.count))")

        let terseRecipes = text(of: try await dispatcher.dispatch(
            name: "moot_list_recipes", arguments: .object([:])))
        #expect(terseRecipes.contains("recipe(s)"))
        #expect(terseRecipes.contains("(terse — pass verbose:true"))
        let verboseRecipes = text(of: try await dispatcher.dispatch(
            name: "moot_list_recipes", arguments: .object(["verbose": .bool(true)])))
        #expect(verboseRecipes.contains("requires: "))
    }

    /// Pins the EXACT key set of a verbose `moot_list_lenses` row, so the Swift
    /// and Rust ports are compared field for field rather than each port being
    /// checked only against itself.
    ///
    /// `output_schema` is present when the tool declares one and the key is
    /// OMITTED when it does not. Neither port may emit a null `output_schema`:
    /// absent in one port and null in the other is a conformance failure.
    /// Swift omits via `if let outputSchema = catalog.outputSchema` in the
    /// verbose row builder (buildCatalogLookup path).
    @Test
    func verboseLensRowKeySetIsExact() async throws {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(
            storage: storage, owner: OwnerCredentials(ownerIdentifier: "catalogue"), now: Self.fixtureCaptureInstant)
        let handle = try await kit.open(
            storage: storage,
            owner: OwnerCredentials(ownerIdentifier: "catalogue"),
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Self.fixtureCaptureInstant)
        defer { Task { try? await kit.close(handle) } }
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        // Empirical check that motivates the omit-on-absent branch: how many
        // callable cognition tools carry no declared output schema. Every v2
        // operation supplies one through
        // AriaV2OperationDescriptor.projectedTool() (outputSchema:
        // projection.outputSchema, non-optional), so this is expected to be 0
        // today. The branch still has to agree across ports.
        let callableNames = Set(ToolProjection.tools().map(\.name))
        let expectedLensNames = Set(AriaV2SelectedCatalog.descriptors
            .filter(\.isLensLaneMember)
            .map(\.publicName))
            .intersection(callableNames)
        let projected = ToolProjection.tools().filter { expectedLensNames.contains($0.name) }
        let missingOutputSchema = projected.filter { $0.outputSchema == nil }
        #expect(missingOutputSchema.isEmpty,
                "callable cognition tools with no output schema: \(missingOutputSchema.map(\.name))")

        let verboseResult = try await dispatcher.dispatch(
            name: "moot_list_lenses", arguments: .object(["verbose": .bool(true)]))
        let verboseRows = try #require(
            data(of: verboseResult)?["tools"]?.arrayValue, "verbose must return tool rows")
        #expect(!verboseRows.isEmpty, "the verbose row set must not be empty")

        // All v2 catalog operations supply an output_schema (the descriptor
        // projection always has one). The expected key set is therefore fixed:
        // a conditional on whether output_schema is present would allow one
        // port to omit it silently while the other includes it, defeating
        // the cross-port agreement check.
        let expectedVerboseKeys: Set<String> = ["name", "description", "input_schema", "output_schema"]
        for row in verboseRows {
            let obj = try #require(row.objectValue)
            let name = try #require(obj["name"]?.stringValue)
            let keys = Set(obj.keys)
            // No port may ever emit a null output_schema.
            #expect(obj["output_schema"] != JSONValue.null,
                    "\(name): output_schema must be omitted, never null")
            #expect(keys == expectedVerboseKeys,
                    "\(name) verbose key set: \(keys.sorted())")
        }

        // The terse row is the same key set minus both schemas.
        let terseResult = try await dispatcher.dispatch(
            name: "moot_list_lenses", arguments: .object([:]))
        let terseRows = try #require(data(of: terseResult)?["tools"]?.arrayValue)
        #expect(
            Set(try terseRows.map { try #require($0.objectValue?["name"]?.stringValue) }) == expectedLensNames,
            "lens row names must equal marked v2 registry entries intersected with callable names")
        for row in terseRows {
            let obj = try #require(row.objectValue)
            let name = try #require(obj["name"]?.stringValue)
            #expect(Set(obj.keys) == ["name", "description"],
                    "\(name) terse key set: \(Set(obj.keys).sorted())")
        }
    }

    // MARK: - lens lane description parity with catalog

    /// Asserts that the `moot_list_lenses` row for `moot_synthesize` carries the
    /// same description as the v2 catalog entry (ToolProjection), and that the
    /// verbose row's `input_schema` uses the canonical property key `estate_id`
    /// and not `estateID`. Guards against the lens lane taking description and
    /// inputSchema from RecipeTools instead of the catalog.
    ///
    /// Compares against the live catalog value rather than a hardcoded string so
    /// the assertion tracks the catalog as it evolves.
    @Test
    func lensLaneDescriptionMatchesCatalogForSynthesize() async throws {
        // Retrieve the catalog description from the live projection — compare
        // against the actual value rather than a hardcoded string so the assertion
        // tracks the catalog rather than freezing today's prose.
        let catalogTools = ToolProjection.tools()
        let catalogEntry = try #require(
            catalogTools.first(where: { $0.name == "moot_synthesize" }),
            "moot_synthesize must be present in ToolProjection.tools()")
        let expectedDescription = catalogEntry.description

        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(
            storage: storage, owner: OwnerCredentials(ownerIdentifier: "catalogue"), now: Self.fixtureCaptureInstant)
        let handle = try await kit.open(
            storage: storage,
            owner: OwnerCredentials(ownerIdentifier: "catalogue"),
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Self.fixtureCaptureInstant)
        defer { Task { try? await kit.close(handle) } }
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        // Verbose row: description must match catalog and input_schema must use estate_id.
        let verboseResult = try await dispatcher.dispatch(
            name: "moot_list_lenses", arguments: .object(["verbose": .bool(true)]))
        let verboseRows = try #require(
            data(of: verboseResult)?["tools"]?.arrayValue,
            "verbose list_lenses must carry a tools array")
        let verboseRow = try #require(
            verboseRows.first(where: { $0.objectValue?["name"] == .string("moot_synthesize") }),
            "moot_synthesize must appear in the verbose lens row set")
        let verboseObj = try #require(verboseRow.objectValue)

        let actualVerboseDesc = verboseObj["description"]?.stringValue ?? "(nil)"
        #expect(
            verboseObj["description"] == .string(expectedDescription),
            "verbose row description must match the catalog: expected \"\(expectedDescription)\" got \"\(actualVerboseDesc)\"")

        // input_schema must carry estate_id (the catalog key), not estateID.
        let inputSchemaProps = verboseObj["input_schema"]?.objectValue?["properties"]?.objectValue
        #expect(
            inputSchemaProps?["estate_id"] != nil,
            "verbose input_schema must carry the property key estate_id")
        #expect(
            inputSchemaProps?["estateID"] == nil,
            "verbose input_schema must NOT carry estateID; the canonical key is estate_id")

        // Terse row: description must also match catalog.
        let terseResult = try await dispatcher.dispatch(
            name: "moot_list_lenses", arguments: .object([:]))
        let terseRows = try #require(
            data(of: terseResult)?["tools"]?.arrayValue,
            "terse list_lenses must carry a tools array")
        let terseRow = try #require(
            terseRows.first(where: { $0.objectValue?["name"] == .string("moot_synthesize") }),
            "moot_synthesize must appear in the terse lens row set")
        let terseObj = try #require(terseRow.objectValue)

        let actualTerseDesc = terseObj["description"]?.stringValue ?? "(nil)"
        #expect(
            terseObj["description"] == .string(expectedDescription),
            "terse row description must match the catalog: expected \"\(expectedDescription)\" got \"\(actualTerseDesc)\"")
    }
}
