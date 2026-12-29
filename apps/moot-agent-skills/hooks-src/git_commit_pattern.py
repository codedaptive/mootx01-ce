import re


# One shell word: unquoted characters, or a "double" or 'single' quoted run.
# It is the value of a global option, so `-c user.name="A B"` is one word.
_SHELL_WORD = r"""(?:[^\s"']|"[^"]*"|'[^']*')+"""

# A `git commit` invocation at a command position: the start of the command
# string, or just after `&&`, `||`, `;`, `|`, `(`, a backtick or a newline.
# Environment assignments and bare `sudo` / `time` prefixes may be interleaved,
# as in `GIT_AUTHOR_NAME=x sudo time git commit`. Prefix options such as
# `sudo -u bob` and `time -p` are not covered. The git binary may be bare or
# given by path, such as /usr/bin/git. Before the subcommand, allow:
#   -C <path>, -c <name=value>: each consumes its required shell-word value;
#   --git-dir, --work-tree, --namespace, --attr-source: each requires a value,
#       separated by whitespace or `=`;
#   --exec-path=<value>: only the equals form can precede a subcommand;
#   other --flags, --options=<value>, and single-letter flags except -C / -c.
# Value-taking names cannot fall back to bare flags: `git -C commit status`,
# `git -c commit.gpgsign=false log` and `git --git-dir commit log` do not match.
# Nor does `git --exec-path commit`, which queries git's executable path.
# There is no generic `--option WORD` branch: `git --no-pager log commit`,
# `git log --grep=commit`, `git show commit` and `git diff -- src/commit.rs`
# cannot skip a different subcommand to reach the word `commit`.
# The subcommand must end at whitespace, a shell separator, redirection or
# end of string, so `commit-graph`, `commit.` and `--no-commit` do not match.
# `echo commit`, `sudo echo commit` and `time make commit` have no git at a
# command position.
GIT_COMMIT_PATTERN = re.compile(
    r"(?:^|[;&|(`\n])[\s;&|(`]*"
    r"(?:(?:[A-Za-z_]\w*=\S*|sudo|time)\s+)*"
    r"(?:[^\s;&|()`]*/)?git\s+"
    r"(?:(?:-[Cc]\s+" + _SHELL_WORD
    + r"|--(?:git-dir|work-tree|namespace|attr-source)(?:=|\s+)" + _SHELL_WORD
    + r"|--exec-path=" + _SHELL_WORD
    + r"|--(?!(?:git-dir|work-tree|namespace|attr-source|exec-path)(?:[=\s]|$))"
    + r"[\w-]+(?:=" + _SHELL_WORD + r")?"
    + r"|-(?![Cc])[A-Za-z])\s+)*"
    r"commit(?=\s|[;&|()`<>]|$)"
)
