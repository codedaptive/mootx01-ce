import Testing
import ServingLib

@Suite("Origin guard")
struct OriginGuardTests {

    @Test(arguments: [
        ("absent" as String, nil as String?, true),
        ("SP and HTAB only", " \t", true),
        ("SP and HTAB around localhost:4242", " \thttp://localhost:4242\t ", true),
        ("loopback IPv4 with port", "http://127.0.0.1:4242", true),
        ("https localhost", "https://localhost", true),
        ("IPv6 with port", "http://[::1]:8080", true),
        ("upper case", "HTTP://LOCALHOST:80", true),
        ("non-ASCII digit port is refused", "http://localhost:\u{0663}", false),
        ("cross origin", "http://evil.example.com", false),
        ("localhost suffix", "http://localhost.evil", false),
        ("IPv4 suffix", "http://127.0.0.1.evil", false),
        ("IPv6 suffix", "http://[::1].evil", false),
        ("localhost subdomain", "https://localhost.attacker.test", false),
        ("userinfo", "http://localhost@evil.example", false),
        ("empty port", "http://localhost:", false),
        ("path after host", "http://localhost/", false),
        ("no scheme", "localhost", false),
        ("NBSP around localhost", "\u{00A0}http://localhost\u{00A0}", false),
        ("U+3000 around localhost", "\u{3000}http://localhost\u{3000}", false),
        ("VT around localhost", "\u{000B}http://localhost\u{000B}", false),
        ("FF around localhost", "\u{000C}http://localhost\u{000C}", false),
        ("NBSP around 127.0.0.1:4242", "\u{00A0}http://127.0.0.1:4242\u{00A0}", false),
        ("U+3000 around 127.0.0.1:4242", "\u{3000}http://127.0.0.1:4242\u{3000}", false),
        ("VT around 127.0.0.1:4242", "\u{000B}http://127.0.0.1:4242\u{000B}", false),
        ("FF around 127.0.0.1:4242", "\u{000C}http://127.0.0.1:4242\u{000C}", false),
    ])
    func isOriginAllowedAcceptsOnlyLoopbackOrigins(name: String, origin: String?, allowed: Bool) {
        #expect(isOriginAllowed(origin) == allowed, "\(name)")
    }
}
