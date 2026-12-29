import PersistenceKit

func withPostgresRedaction<T>(
    _ forms: PostgresSecretForms,
    isolation: isolated (any Actor)? = #isolation,
    _ body: () async throws -> T
) async throws -> T {
    do {
        return try await body()
    } catch {
        throw postgresRedacted(error, forms)
    }
}
