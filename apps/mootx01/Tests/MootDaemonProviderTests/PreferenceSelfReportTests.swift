import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider

// MARK: - Preference record and store tests

// MARK: - Self-report: preference domain committed to digest

@Suite("ProviderPreference self-report coverage (P2 / MACD-3B2)")
struct PreferenceSelfReportTests {

    @Test("digestInput() contains the preference domain string")
    func digestContainsDomain() {
        let bytes = ProviderSelfReport.digestInput()
        // The preference domain is embedded as a length-prefixed UTF-8 string.
        // Search for the UTF-8 byte subsequence within the digest input to
        // confirm the domain is committed.  No Swift Algorithms dependency —
        // use a simple containment search via Data.range(of:).
        let domainData = Data(providerPreferenceDomain.utf8)
        let digestData = Data(bytes)
        let found = digestData.range(of: domainData) != nil
        #expect(found, "digestInput() must contain the preference domain bytes")
    }

    @Test("canonicalReport() contains preferenceDomain key")
    func canonicalReportContainsKey() {
        let report = ProviderSelfReport.canonicalReport()
        #expect(report.contains("\"preferenceDomain\""), "canonicalReport must include preferenceDomain key")
        #expect(report.contains("MOOTX01-PROVIDER-PREFERENCE-v1"), "canonicalReport must include the domain value")
    }

    @Test("digestInput() commits every macTranscriptFields name")
    func digestCommitsTranscriptFieldNames() {
        // A rename of any transcript field must change the module digest, or
        // the two shells could disagree about the MAC transcript while
        // reporting identical digests.  Assert each name's UTF-8 bytes appear
        // in the digest input (they are length-prefixed strings, so byte
        // containment of the exact name is the correct check).
        let digestData = Data(ProviderSelfReport.digestInput())
        for name in ProviderPreference.macTranscriptFields {
            let nameData = Data(name.utf8)
            #expect(
                digestData.range(of: nameData) != nil,
                "digestInput() must commit transcript field name '\(name)'"
            )
        }
    }

    @Test("canonicalReport() emits the preferenceTranscriptFields key with all names")
    func canonicalReportEmitsTranscriptFields() {
        let report = ProviderSelfReport.canonicalReport()
        #expect(
            report.contains("\"preferenceTranscriptFields\""),
            "canonicalReport must include the preferenceTranscriptFields key"
        )
        for name in ProviderPreference.macTranscriptFields {
            #expect(
                report.contains("\"\(name)\""),
                "canonicalReport preferenceTranscriptFields must list '\(name)'"
            )
        }
    }
}
