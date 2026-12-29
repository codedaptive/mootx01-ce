import json
import os
import urllib.request

from update_check_constants import DEFAULT_URL, TIMEOUT_SECONDS, USER_AGENT
from validated_version import validated_version


def fetch_latest_version():
    """Fetch the release payload and return its tag_name validated, or None.

    Any failure (network, HTTP error, non-JSON body, a missing or rejected
    tag_name) returns None, which the caller treats as no tag.
    """
    url = os.environ.get("MOOTX01_UPDATE_URL", DEFAULT_URL)
    try:
        request = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
        with urllib.request.urlopen(request, timeout=TIMEOUT_SECONDS) as response:
            payload = json.load(response)
        return validated_version(payload.get("tag_name"))
    except Exception:
        return None
