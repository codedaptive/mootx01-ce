"""The nesting depth the deep-nesting client-contract tests use (not collected by pytest)."""

# On macOS arm64 with Python 3.14/3.15, repr/str hit a C-stack limit around
# 70,000-75,000 levels on the 8 MiB main thread; repr takes about 10 s there.
# On 3.15, sys.setrecursionlimit() does not move that limit.
# _call_on_small_stack uses 6 MiB: repr raises around 26,600 levels (3.14) /
# 28,400 (3.15), while json.loads decodes up to about 43,400 / 48,800.
# At 36,000 the decoder succeeds and repr raises on those measured versions.
# On 3.11 the recursion limit is about 1,000; on 3.12 the fixed C counter is
# about 10,000. The real decoder and repr raise before 36,000. On 3.12, 4 MiB and
# 6 MiB stacks raise cleanly at this depth; 3 MiB crashes at 10,000.
# Python 3.10 and 3.13 were unavailable to probe. On 3.14/3.15 json.dumps
# encodes a 100,000-deep list, so the encoder failure is simulated.
_DEEP = 36_000
