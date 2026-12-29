"""Tests for mode_precommit_check (hooks-src/mode_precommit_check.py)
and the GIT_COMMIT_PATTERN it reads (git_commit_pattern.py).

Behaviour covered:
  the pre-commit check fires only when `commit` is git's subcommand, also
      behind sudo, time, leading VAR=value assignments and `cd ... &&`, and
      past git's global options including those that take a value (-C, -c,
      --git-dir, --work-tree, --namespace, --attr-source); a value spelled
      `commit` is not the subcommand.
"""

import json
import unittest
import uuid

from _hook_case import (
    HookCase,
    moot_hooks,
    sibling,
)

GIT_COMMIT_PATTERN = sibling("git_commit_pattern").GIT_COMMIT_PATTERN


class TestCommitSubcommand(HookCase):
    """the pre-commit reminder fires only for git's commit subcommand."""

    def precommit_output(self, command):
        """Run precommit-check on `command` with a pending plan that has a known location."""
        sid = "c6-%s" % uuid.uuid4().hex
        moot_hooks.save_state(sid, {"plan_pending": "0123456789ab",
                                    "plan_location": "plans/proj/plan-a"})
        return self.capture(moot_hooks.mode_precommit_check,
                            {"session_id": sid, "tool_input": {"command": command}})

    def assertReminds(self, command):
        output = self.precommit_output(command)
        self.assertTrue(output.strip(), "expected a pre-commit reminder for %r" % command)
        self.assertEqual(json.loads(output)["hookSpecificOutput"]["hookEventName"],
                         "PreToolUse")

    def assertSilent(self, command):
        output = self.precommit_output(command)
        self.assertEqual(output, "", "expected no reminder for %r, got %r" % (command, output))

    def test_commit_with_message_is_a_commit(self):
        self.assertReminds("git commit -m x")

    def test_commit_after_dash_C_is_a_commit(self):
        self.assertReminds("git -C dir commit")

    def test_commit_after_cd_and_is_a_commit(self):
        self.assertReminds("cd x && git commit -m y")

    def test_commit_after_dash_c_config_is_a_commit(self):
        self.assertReminds("git -c user.name=X commit -m y")

    def test_commit_after_no_pager_is_a_commit(self):
        self.assertReminds("git --no-pager commit")

    def test_bare_commit_is_a_commit(self):
        self.assertReminds("git commit")

    def test_diff_of_a_path_named_commit_is_not_a_commit(self):
        self.assertSilent("git diff -- src/commit.rs")

    def test_grep_for_the_word_commit_is_not_a_commit(self):
        self.assertSilent("git log --grep=commit")

    def test_git_log_is_not_a_commit(self):
        self.assertSilent("git log")

    def test_revert_no_commit_is_not_a_commit(self):
        self.assertSilent("git revert --no-commit HEAD")

    def test_commit_graph_is_not_a_commit(self):
        self.assertSilent("git commit-graph write")

    def test_echo_of_commit_is_not_a_commit(self):
        self.assertSilent("echo commit")

    def test_show_of_commit_word_is_not_a_commit(self):
        self.assertSilent("git show commit")

    def assertIsCommit(self, command):
        """GIT_COMMIT_PATTERN finds a git commit invocation in `command`."""
        self.assertIsNotNone(GIT_COMMIT_PATTERN.search(command),
                             "expected a git commit in %r" % command)

    def assertIsNotCommit(self, command):
        """GIT_COMMIT_PATTERN finds no git commit invocation in `command`."""
        match = GIT_COMMIT_PATTERN.search(command)
        self.assertIsNone(match, "expected no git commit in %r, matched %r"
                          % (command, match and match.group(0)))

    def test_commit_with_stdout_redirect_is_a_commit(self):
        self.assertIsCommit("git commit>/dev/null")

    def test_commit_with_stdin_redirect_is_a_commit(self):
        self.assertIsCommit("git commit<msg")

    def test_sudo_before_git_is_a_commit(self):
        self.assertIsCommit("sudo git commit -m x")

    def test_time_before_git_is_a_commit(self):
        self.assertIsCommit("time git commit -m x")

    def test_env_assignment_before_sudo_is_a_commit(self):
        self.assertIsCommit("GIT_AUTHOR_NAME=x sudo git commit")

    def test_git_dir_as_a_separate_word_is_a_commit(self):
        self.assertIsCommit("git --git-dir .git commit -m x")

    def test_git_dir_with_equals_is_a_commit(self):
        self.assertIsCommit("git --git-dir=.git commit")

    def test_work_tree_as_a_separate_word_is_a_commit(self):
        self.assertIsCommit("git --work-tree /tmp/w commit -m x")

    def test_namespace_as_a_separate_word_is_a_commit(self):
        self.assertIsCommit("git --namespace ns commit")

    def test_attr_source_as_a_separate_word_is_a_commit(self):
        self.assertIsCommit("git --attr-source HEAD commit")

    def test_cd_then_sudo_is_a_commit(self):
        self.assertIsCommit("cd x && sudo git commit")

    def test_dash_c_value_spelled_commit_is_not_a_commit(self):
        # The word after -c is git's config pair, so the subcommand is `log`.
        self.assertIsNotCommit("git -c commit.gpgsign=false log")

    def test_dash_C_value_spelled_commit_is_not_a_commit(self):
        # The word after -C is the directory, so the subcommand is `status`.
        self.assertIsNotCommit("git -C commit status")

    def test_git_dir_value_spelled_commit_is_not_a_commit(self):
        self.assertIsNotCommit("git --git-dir commit log")

    def test_attr_source_value_spelled_commit_is_not_a_commit(self):
        self.assertIsNotCommit("git --attr-source commit log")

    def test_exec_path_followed_by_commit_word_is_not_a_commit(self):
        self.assertIsNotCommit("git --exec-path commit")

    def test_no_pager_then_log_naming_commit_is_not_a_commit(self):
        self.assertIsNotCommit("git --no-pager log commit")

    def test_sudo_before_echo_of_commit_is_not_a_commit(self):
        self.assertIsNotCommit("sudo echo commit")

    def test_time_before_make_commit_is_not_a_commit(self):
        self.assertIsNotCommit("time make commit")


if __name__ == "__main__":
    unittest.main()
