# Security

## Reporting a vulnerability

**Do not open a public issue for a security problem.**

Use GitHub's
[Report a vulnerability](https://github.com/codedaptive/mootx01-plugin/security/advisories/new)
form under this repository's Security tab, or email
<security@codedaptive.com>.

A useful report names the package affected, the version or commit,
and enough detail to reproduce what you observed. Do not include
secrets or private estate data.

## What to expect

We follow coordinated disclosure, on the timeline most open-source projects use:

- **Acknowledgement within 3 business days** of your report.
- **An assessment within 10 business days**: whether we confirm the problem, how severe it is, and our plan.
- **A fix and public disclosure within 90 days** of the report. When a fix ships sooner, we disclose when it ships. We publish a GitHub Security Advisory naming the fixed version, with a CVE for a confirmed vulnerability in a released version.
- **A problem being exploited now** is fixed first, and we may disclose within 7 days so users can protect themselves.

If a fix needs longer than 90 days, we tell you why and agree a new date with you. We keep you informed while we work, and we are glad to credit reporters in the advisory. There is no bug bounty.

## Known, accepted advisories

Two dependencies are flagged as unmaintained, and no fixed release exists for
either. RUSTSEC-2024-0436 is `paste`, reached through candle, gemm, metal and
tokenizers. RUSTSEC-2026-0543 is `chrono`. Neither reports an exploitable
vulnerability. We track both and will move off them when the upstream crates do.
