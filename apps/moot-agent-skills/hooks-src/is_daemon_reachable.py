def is_daemon_reachable(port=4242, timeout=0.5):
    """Return True if something accepts a TCP connection on 127.0.0.1:`port`.

    Loopback only: no other address is probed, and nothing is sent. 4242 is the
    default port of the resident mootx01 daemon. The 0.5 s timeout means an
    unresponsive port cannot hold up the hook. mode_stop and mode_plan_approved
    use the answer to decide whether a writeback can land now. Every failure
    path returns False silently (offline, wrong port, permission denied,
    platform mismatch, timeout).
    """
    import socket
    try:
        with socket.create_connection(("127.0.0.1", port), timeout=timeout):
            return True
    except Exception:
        return False
