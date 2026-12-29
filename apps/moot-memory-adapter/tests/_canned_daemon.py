"""The loopback HTTP stub the client-contract tests send their requests to (not collected by pytest)."""

import http.server
import json
import threading

from _result_reply import _result_reply


class _CannedDaemon:
    """Loopback HTTP stub standing in for the daemon's MCP endpoint.

    The request body is recorded before the reply is written. So by the time
    execute() returns, the stub has already recorded whatever the client sent.
    `reply` is the body returned for every POST. A dict or list is serialised with
    json.dumps. Bytes are sent as they are, for a body that json.dumps cannot build,
    such as a value nested past the encoder's depth limit.
    """

    def __init__(self):
        self.reply = _result_reply("ok")
        self._bodies = []
        self._httpd = None
        self._thread = None

    def start(self):
        """Bind to a free loopback port, serve in a daemon thread, return the base URL."""
        stub = self

        class _Handler(http.server.BaseHTTPRequestHandler):
            def do_POST(self):
                length = int(self.headers.get("Content-Length", "0"))
                stub._bodies.append(self.rfile.read(length))
                reply = stub.reply
                payload = reply if isinstance(reply, bytes) else json.dumps(reply).encode()
                self.send_response(200)
                self.send_header("Content-Type", "application/json")
                self.send_header("Content-Length", str(len(payload)))
                self.end_headers()
                self.wfile.write(payload)

            def log_message(self, *args):
                # Keeps the test output free of the per-request access log.
                pass

        # Port 0 lets the OS pick a currently free loopback port for this server.
        self._httpd = http.server.ThreadingHTTPServer(("127.0.0.1", 0), _Handler)
        # shutdown() waits for one poll cycle, and the default 0.5 s would make every
        # test wait that long. 0.05 s keeps the per-test teardown short.
        self._thread = threading.Thread(
            target=self._httpd.serve_forever, kwargs={"poll_interval": 0.05}, daemon=True)
        self._thread.start()
        return f"http://127.0.0.1:{self._httpd.server_address[1]}"

    def stop(self):
        """Shut the server down and release its socket."""
        self._httpd.shutdown()
        self._httpd.server_close()
        self._thread.join(timeout=5)

    def requests(self):
        """Return the parsed JSON body of every POST received so far, in order."""
        return [json.loads(raw) for raw in self._bodies]
