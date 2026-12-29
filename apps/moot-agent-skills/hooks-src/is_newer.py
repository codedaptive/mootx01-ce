def is_newer(remote, local):
    """True when remote is strictly newer than local (conservative)."""
    rcore, rpre = remote
    lcore, lpre = local
    length = max(len(rcore), len(lcore))
    rcore += (0,) * (length - len(rcore))
    lcore += (0,) * (length - len(lcore))
    if rcore != lcore:
        return rcore > lcore
    # Same numeric core: a stable release is newer than a local prerelease.
    return lpre and not rpre
