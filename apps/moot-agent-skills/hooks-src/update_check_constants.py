DEFAULT_URL = "https://api.github.com/repos/codedaptive/mootx01-ce/releases/latest"
RELEASES_PAGE = "https://github.com/codedaptive/mootx01-ce/releases"
USER_AGENT = "mootx01-update-check"
THROTTLE_SECONDS = 24 * 60 * 60
TIMEOUT_SECONDS = 3
# Longest release version accepted, counted after one leading "v" is dropped.
# Real versions are far shorter; the cap bounds what can reach the notice.
MAX_VERSION_LENGTH = 64
