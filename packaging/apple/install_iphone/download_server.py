import http.server
import ipaddress
import re
import time
import urllib.parse


class DownloadServer(http.server.ThreadingHTTPServer):
    def __init__(self, site, *, addresses):
        self.site = site
        self.allowed = {ipaddress.ip_address(address) for address in addresses}
        if not self.allowed:
            raise SystemExit("The selected iPhone has no Tailscale addresses.")
        self.expires = time.time() + 3600
        self.timeout = 1
        super().__init__(("127.0.0.1", 0), _Request)

    @property
    def expired(self):
        return time.time() >= self.expires


class _Request(http.server.BaseHTTPRequestHandler):
    timeout = 30

    def handle(self):
        # Tailscale supplies the original address before the HTTP request.
        # Ignore forwarding headers in the request itself.
        header = self.rfile.readline(109).split()
        if len(header) != 6 or header[0] != b"PROXY" or header[1] not in (b"TCP4", b"TCP6"):
            return

        try:
            address = ipaddress.ip_address(header[2].decode("ascii"))
        except ValueError:
            return

        if address not in self.server.allowed or self.server.expired:
            self.wfile.write(b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
            return

        super().handle()

    def do_HEAD(self):
        self.deliver(head=True)

    def do_GET(self):
        self.deliver(head=False)

    def deliver(self, *, head):
        path = urllib.parse.urlsplit(self.path).path
        if path not in self.server.site or self.server.expired:
            self.send_error(404)
            return

        content_type, body = self.server.site[path]
        start, end = 0, len(body) - 1
        partial = re.fullmatch(r"bytes=(\d{1,20})-(\d{0,20})", self.headers.get("Range", ""))
        if partial:
            start = int(partial[1])
            if partial[2]:
                end = min(end, int(partial[2]))
            if start > end:
                self.send_error(416)
                return

        self.send_response(206 if partial else 200)
        if partial:
            self.send_header("Content-Range", f"bytes {start}-{end}/{len(body)}")
        self.send_header("Content-Type", content_type)
        self.send_header("Content-Length", str(end - start + 1))
        self.send_header("Cache-Control", "no-store")
        self.send_header("Referrer-Policy", "no-referrer")
        self.send_header("Accept-Ranges", "bytes")
        self.end_headers()

        if not head:
            self.wfile.write(memoryview(body)[start:end + 1])
            if path.endswith(".ipa"):
                sent = end - start + 1
                if sent == len(body):
                    print(f"Sent Agent.ipa ({sent:,} bytes).", flush=True)
                    print("Open Agent on the iPhone to confirm installation.", flush=True)
                else:
                    print(f"Sent Agent.ipa bytes {start:,}–{end:,} of {len(body):,}.", flush=True)

    def log_request(self, code="-", size="-"):
        # Safari also fetches the manifest and icon. Only report the app transfer.
        pass
