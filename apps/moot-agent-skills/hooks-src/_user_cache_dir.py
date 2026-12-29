import os


def _user_cache_dir():
    xdg = os.environ.get("XDG_CACHE_HOME")
    if xdg:
        return os.path.join(xdg, "mootx01")
    return os.path.join(os.path.expanduser("~"), ".cache", "mootx01")
