# Plan capture. The hook cannot call moot itself (MCP tools belong to the
# agent), so each message is an instruction the agent carries out on its next
# turn. On PostToolUse and PreToolUse the hook prints the JSON form built by
# inject_context ({"hookSpecificOutput": {"hookEventName": ...,
# "additionalContext": ...}}) and leaves the decision field unset, so the tool
# call proceeds. Hook reference for that format:
# https://docs.claude.com/en/docs/claude-code/hooks
PLAN_APPROVED_MESSAGE = (
    "[MOOTx01 plan capture] A plan was just approved. File it now with "
    "moot_file_memory to `{location}`, with the plan text verbatim in the "
    "body. Project is the repository name; slug comes from the plan's own "
    "title. This is the one artifact a later session cannot reconstruct."
)

PLAN_REAPPROVED_LINE = (
    " This same plan text (hash {plan_hash}) was already approved in this "
    "session: update the existing note at `{location}` rather than filing a "
    "second one."
)

PLAN_ESTATE_UNREACHABLE_LINE = (
    " The MOOTx01 estate is unreachable right now (nothing is listening on "
    "127.0.0.1:4242), so the filing may not land: paste the plan somewhere "
    "durable as well, such as a file in the repository or the handoff you "
    "leave for the next session."
)

PLAN_PRECOMMIT_MESSAGE = (
    "[MOOTx01 plan capture] The approved plan for this session is not in moot "
    "yet. File it now to `{location}` while you still have it — this is "
    "the last moment it is cheap. Then continue with the commit."
)

# The plan-capture location. Each project is a room whose drawers are its
# plans, so the plan history stays queryable on its own.
PLAN_LOCATION = "plans/{project}/{slug}"
