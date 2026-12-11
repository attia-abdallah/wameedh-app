"""Gets the Google Drive refresh token for wameedhapp@gmail.com (decided 10 Dec: uploads
act as that account with the drive.file scope only).

abdallah runs this once, in his own terminal (not through Claude, so the secret never
enters a conversation):

    python tools/drive-token.py

It asks for the OAuth client ID and secret (Google Cloud > Clients > the Desktop client),
opens Google's sign-in in the browser, and prints the refresh token. Paste it into Vercel
(Project > Settings > Environment Variables) as GOOGLE_DRIVE_REFRESH_TOKEN, together with
GOOGLE_CLIENT_ID and GOOGLE_CLIENT_SECRET. Nothing is written to disk.

Only the Python standard library is used.
"""

import http.server
import json
import secrets
import socket
import threading
import urllib.parse
import urllib.request
import webbrowser

SCOPE = "https://www.googleapis.com/auth/drive.file"


def free_port() -> int:
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


def main() -> None:
    client_id = input("OAuth client ID: ").strip()
    # Shown as typed: Windows terminals won't paste into a hidden prompt. It stays in
    # this window only; close the window when done.
    client_secret = input("OAuth client secret: ").strip()
    port = free_port()
    redirect = f"http://127.0.0.1:{port}"
    state = secrets.token_urlsafe(16)
    got: dict = {}

    class Handler(http.server.BaseHTTPRequestHandler):
        def do_GET(self):  # noqa: N802 (the standard library's name)
            q = urllib.parse.parse_qs(urllib.parse.urlparse(self.path).query)
            if q.get("state", [""])[0] == state and "code" in q:
                got["code"] = q["code"][0]
                body = "Done. You can close this tab and go back to the terminal."
            else:
                got["error"] = q.get("error", ["no code"])[0]
                body = "Something went wrong; look at the terminal."
            self.send_response(200)
            self.send_header("Content-Type", "text/plain; charset=utf-8")
            self.end_headers()
            self.wfile.write(body.encode())

        def log_message(self, *args):
            pass

    server = http.server.HTTPServer(("127.0.0.1", port), Handler)
    thread = threading.Thread(target=server.handle_request)
    thread.start()

    url = "https://accounts.google.com/o/oauth2/v2/auth?" + urllib.parse.urlencode({
        "client_id": client_id,
        "redirect_uri": redirect,
        "response_type": "code",
        "scope": SCOPE,
        "access_type": "offline",
        "prompt": "consent",
        "state": state,
    })
    print("\nSign in as wameedhapp@gmail.com in the browser that opens.")
    print("If nothing opens, paste this address into a browser:\n" + url + "\n")
    webbrowser.open(url)
    thread.join()
    server.server_close()

    if "code" not in got:
        raise SystemExit(f"Google did not give a code: {got.get('error')}")

    data = urllib.parse.urlencode({
        "code": got["code"],
        "client_id": client_id,
        "client_secret": client_secret,
        "redirect_uri": redirect,
        "grant_type": "authorization_code",
    }).encode()
    with urllib.request.urlopen("https://oauth2.googleapis.com/token", data) as r:
        token = json.load(r)
    refresh = token.get("refresh_token")
    if not refresh:
        raise SystemExit("No refresh token came back. Remove the app's access at "
                         "myaccount.google.com/permissions and run this again.")
    if token.get("scope") != SCOPE:
        print(f"Note: the access granted is {token.get('scope')!r}")
    print("\nGOOGLE_DRIVE_REFRESH_TOKEN (paste into Vercel, then close this window):\n")
    print(refresh)


if __name__ == "__main__":
    main()
