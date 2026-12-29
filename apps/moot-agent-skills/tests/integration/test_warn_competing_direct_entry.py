"""Tests for warn_competing_direct_entry
(hooks-src/warn_competing_direct_entry.py).

Behaviour covered:
  warn_competing_direct_entry warns about MOOTx01 entries under a key other
      than `mootx01`, and its message does not claim `mootx01 upgrade` removes them.
"""

import io
import json
import os
import re
import unittest
from contextlib import redirect_stdout
from unittest.mock import patch

from _hook_case import (
    HookCase,
    sibling,
)

warn_competing_direct_entry = (
    sibling("warn_competing_direct_entry").warn_competing_direct_entry)


class TestCompetingEntry(HookCase):
    """warn about competing MOOTx01 entries that are not under the mootx01 key."""

    def write_claude_json(self, text):
        with open(os.path.join(self.home, ".claude.json"), "w", encoding="utf-8") as fh:
            fh.write(text)

    def write_servers(self, servers):
        self.write_claude_json(json.dumps({"mcpServers": servers}))

    def warning_output(self):
        """Run warn_competing_direct_entry with HOME pointed at the temp home."""
        buf = io.StringIO()
        with patch.dict(os.environ, {"HOME": self.home}), redirect_stdout(buf):
            warn_competing_direct_entry()
        return buf.getvalue()

    def assertWarningLines(self, output, *names):
        """One printed line per competing entry, each naming its key and the config path."""
        lines = [line for line in output.splitlines() if line.strip()]
        self.assertEqual(len(lines), len(names),
                         "expected one warning per competing entry, got %r" % output)
        for name in names:
            self.assertIn(name, output)
        self.assertIn(".claude.json", output)

    def assertSilent(self, output):
        self.assertEqual(output, "", "expected no warning, got %r" % output)

    def test_mootx01_keyed_loopback_entry_is_silent(self):
        self.write_servers({"mootx01": {"url": "http://127.0.0.1:4242"}})
        self.assertSilent(self.warning_output())

    def test_memory_keyed_loopback_entry_warns_and_names_key_and_path(self):
        self.write_servers({"memory": {"url": "http://127.0.0.1:4242"}})
        self.assertWarningLines(self.warning_output(), "memory")

    def test_memory_keyed_stdio_server_is_silent(self):
        self.write_servers({"memory": {"command": "npx",
                                       "args": ["-y", "@modelcontextprotocol/server-memory"]}})
        self.assertSilent(self.warning_output())

    def test_other_key_running_mootx01_serve_warns(self):
        self.write_servers({"old": {"command": "/usr/local/bin/mootx01", "args": ["serve"]}})
        self.assertWarningLines(self.warning_output(), "old")

    def test_other_key_running_mootx01_proxy_warns(self):
        self.write_servers({"old": {"command": "mootx01", "args": ["proxy"]}})
        self.assertWarningLines(self.warning_output(), "old")

    def test_serve_with_db_argument_is_another_estate_and_silent(self):
        self.write_servers({"memory": {"command": "mootx01",
                                       "args": ["serve", "--db", "/x"]}})
        self.assertSilent(self.warning_output())

    def test_serve_with_db_equals_argument_is_another_estate_and_silent(self):
        self.write_servers({"old": {"command": "mootx01", "args": ["serve", "--db=/x"]}})
        self.assertSilent(self.warning_output())

    def test_loopback_other_port_is_silent(self):
        self.write_servers({"memory": {"url": "http://127.0.0.1:4243"}})
        self.assertSilent(self.warning_output())

    def test_loopback_url_with_a_path_is_silent(self):
        self.write_servers({"memory": {"url": "http://127.0.0.1:4242/x"}})
        self.assertSilent(self.warning_output())

    def test_localhost_loopback_url_warns(self):
        self.write_servers({"old": {"url": "http://localhost:4242"}})
        self.assertWarningLines(self.warning_output(), "old")

    def test_command_basename_must_be_exactly_mootx01(self):
        self.write_servers({"old": {"command": "/usr/local/bin/mootx01-ce",
                                    "args": ["serve"]}})
        self.assertSilent(self.warning_output())

    def test_mootx01_without_serve_or_proxy_is_silent(self):
        self.write_servers({"old": {"command": "mootx01", "args": ["--version"]}})
        self.assertSilent(self.warning_output())

    def test_each_competing_entry_warns_once(self):
        self.write_servers({
            "memory": {"url": "http://127.0.0.1:4242"},
            "old": {"command": "mootx01", "args": ["serve"]},
        })
        self.assertWarningLines(self.warning_output(), "memory", "old")

    def test_missing_config_file_is_silent(self):
        self.assertSilent(self.warning_output())

    def test_invalid_json_config_is_silent(self):
        self.write_claude_json("{not json")
        self.assertSilent(self.warning_output())

    def test_mcpservers_that_is_not_a_dict_is_silent(self):
        self.write_claude_json('{"mcpServers": ["memory"]}')
        self.assertSilent(self.warning_output())

    def test_warning_says_keep_one_entry_and_remove_the_other_by_hand(self):
        self.write_servers({"memory": {"url": "http://127.0.0.1:4242"}})
        output = self.warning_output()
        self.assertRegex(output, r"keep (?:exactly |only )?one")
        self.assertIn("by hand", output)

    def test_warning_says_the_entry_may_open_a_second_connection(self):
        self.write_servers({"memory": {"url": "http://127.0.0.1:4242"}})
        self.assertIn("second connection", self.warning_output())

    def test_warning_does_not_claim_mootx01_upgrade_removes_the_entry(self):
        # `mootx01 upgrade` only dedupes the mootx01 key, so the warning must not
        # say it removes this entry. A sentence that mentions upgrade and removal
        # without a negation or "only" is such a claim.
        self.write_servers({"memory": {"url": "http://127.0.0.1:4242"}})
        output = self.warning_output()
        claims = []
        for sentence in re.split(r"[.;\n]", output):
            lowered = sentence.lower()
            if ("upgrade" in lowered and "remov" in lowered
                    and not re.search(r"\b(?:not|never|only|doesn't|does not)\b", lowered)):
                claims.append(sentence.strip())
        self.assertEqual(claims, [], "the warning must not say upgrade removes the entry")


if __name__ == "__main__":
    unittest.main()
