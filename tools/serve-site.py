"""Serves a finished build of the app on this PC, for tools/run-desktop.ps1.

    python tools/serve-site.py <folder> [port]

Any address that isn't a file gets the app itself, as on app.wameedh.tech.
"""

import functools
import http.server
import os
import sys


class Site(http.server.SimpleHTTPRequestHandler):
    def send_head(self):
        path = self.translate_path(self.path)
        if not os.path.isfile(path):
            self.path = "/index.html"
        return super().send_head()

    def end_headers(self):
        self.send_header("Cache-Control", "no-store")
        super().end_headers()

    def log_message(self, *args):
        pass


folder = sys.argv[1]
port = int(sys.argv[2]) if len(sys.argv) > 2 else 1420
handler = functools.partial(Site, directory=folder)
http.server.ThreadingHTTPServer(("127.0.0.1", port), handler).serve_forever()
