// SkipReportRenderedPathVectors.swift
//
// The rendered-path vectors the skip-report tests share: the unit target's
// `MultiEstateMountSkipReportTests` checks the redaction of the skip line itself, and the
// integration target's suite of the same name checks the runtime report that writes it.

public enum SkipReportRenderedPathVectors {

    /// The public text both rendered-path tests expect for the producer's skip line (S-275): the
    /// database path as `ServeCommand.EstateFormatRefusal` renders it, a quoted, escaped Debug
    /// field, is replaced whole, its quotes and escapes included, by an unquoted `[private-path]`.
    public static let publicText: String = "mootx01 serve: mount 'lab' skipped: cannot open SQLite estate at [private-path]: estate-format store: estate format storage failure: stamp read failed; run `mootx01 db unmount lab`."

    /// The rendered-path cases: a database path (embedded quotes; tab and newline; a Windows
    /// path with backslashes; quote and backslash mixed) and its directory, which is a prefix
    /// of the path. The producer's refusal prints the path with `String.debugDescription`.
    public static let cases: [(database: String, directory: String, publicText: String)] = [
        ("/tmp/Client \"X\" Secret Merger/lab/estate.sqlite", "/tmp/Client \"X\" Secret Merger/lab",
         publicText),
        ("/tmp/Client\tSecret\nMerger/lab/estate.sqlite", "/tmp/Client\tSecret\nMerger/lab",
         publicText),
        ("C:\\Client Acme Merger\\lab\\estate.sqlite", "C:\\Client Acme Merger\\lab",
         publicText),
        ("/tmp/Client \"A\\B\" Merger/lab/estate.sqlite", "/tmp/Client \"A\\B\" Merger/lab",
         publicText),
    ]
}
