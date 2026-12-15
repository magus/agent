"""Build Agent and serve a one-hour Safari install link for one iPhone on Tailscale."""

import argparse
import datetime
import json
import os
import shutil
import signal
import subprocess
import sys
import time

import build_app

from .build_site import build_site
from .download_server import DownloadServer


def main():
    signal.signal(signal.SIGTERM, stop)
    signal.signal(signal.SIGHUP, stop)
    try:
        install()
    except KeyboardInterrupt:
        pass
    except subprocess.CalledProcessError as error:
        sys.exit(str(error))


def install():
    parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    parser.add_argument("phone", help="The iPhone's device name in Tailscale.")
    parser.add_argument("--debug", action="store_true", help="Include the debug overlay.")
    args = parser.parse_args()

    if not shutil.which("tailscale"):
        parser.error("Install the Tailscale CLI on this Mac first.")

    status = tailscale_json("status")
    local = status.get("Self") or {}
    host = local.get("DNSName", "").rstrip(".")
    if not host or not local.get("Online"):
        parser.error("Connect this Mac to Tailscale first.")
    if host not in (status.get("CertDomains") or []):
        parser.error("Enable HTTPS certificates for this Mac in Tailscale.")

    phone = find_phone(status, name=args.phone)
    check_port()

    print(f"Building Agent for {args.phone}…", flush=True)
    os.chdir(build_app.REPO_DIR)
    with build_app.signed_app("iphone", debug=args.debug) as app:
        site = build_site(app, host=host)

    # The build can take several minutes. Recheck the device and port before serving.
    current = find_phone(tailscale_json("status"), name=args.phone)
    if not current.get("ID") or current["ID"] != phone.get("ID"):
        raise SystemExit(f"The Tailscale device named {args.phone} changed during the build.")

    check_port()
    serve(site, host=host, phone=current)


def tailscale_json(*command):
    output = subprocess.check_output(["tailscale", *command, "--json"], text=True)
    return json.loads(output)


def find_phone(status, *, name):
    phone_by_name = {}
    for peer in (status.get("Peer") or {}).values():
        if peer["OS"] == "iOS" and peer["Online"] and peer["TailscaleIPs"]:
            device = peer["DNSName"].split(".")[0].lower()
            if device == name.lower() and device in phone_by_name:
                raise SystemExit(f"More than one online iOS device is named {name}.")
            phone_by_name[device] = peer

    phone = phone_by_name.get(name.lower())
    if phone is None:
        choices = ", ".join(sorted(phone_by_name)) or "none"
        raise SystemExit(f"Connect {name} to Tailscale. Online iOS devices: {choices}")
    return phone


def check_port():
    if private_route() is not None:
        raise SystemExit("Tailscale Serve already uses port 443. Check 'tailscale serve status --json'.")


def private_route():
    config = tailscale_json("serve", "status") or {}
    foreground = config.get("Foreground", {}).values()
    for entry in [config, *foreground]:
        if any(entry.get("AllowFunnel", {}).values()):
            raise SystemExit("Tailscale Funnel is enabled. Agent requires a private route.")

    if "443" in config.get("TCP", {}):
        raise SystemExit("A persistent Tailscale route already uses port 443.")

    route = None
    for entry in foreground:
        if "443" in entry.get("TCP", {}):
            if route is not None:
                raise SystemExit("Multiple Tailscale routes use port 443.")
            route = entry["TCP"]["443"]
    return route


def serve(site, *, host, phone):
    with DownloadServer(site, addresses=phone["TailscaleIPs"]) as server:
        target = f"tcp://127.0.0.1:{server.server_port}"
        command = [
            "tailscale", "serve", "--proxy-protocol=1", "--tls-terminated-tcp=443", target,
        ]
        # The macOS CLI can be a shell wrapper. Stop just this route and its child.
        with subprocess.Popen(command, stdout=subprocess.DEVNULL, start_new_session=True) as proxy:
            try:
                wait_for_route(proxy, target=target)
                expiry = datetime.datetime.fromtimestamp(server.expires).astimezone()
                device = phone["DNSName"].rstrip(".")
                print("Verified private Tailscale route on port 443.", flush=True)
                print(f"Downloads limited to {device} until {expiry:%H:%M %Z}.", flush=True)
                print(f"Open https://{host}/ in Safari and tap Install Agent.", flush=True)
                print("Press Ctrl+C to stop.", flush=True)

                while not server.expired:
                    if proxy.poll() is not None:
                        raise SystemExit("Tailscale stopped serving the install page.")
                    server.handle_request()
                print("The install link expired.", flush=True)
            finally:
                if proxy.poll() is None:
                    os.killpg(proxy.pid, signal.SIGINT)
                    try:
                        proxy.wait(timeout=5)
                    except subprocess.TimeoutExpired:
                        os.killpg(proxy.pid, signal.SIGTERM)


def wait_for_route(proxy, *, target):
    deadline = time.monotonic() + 12
    while proxy.poll() is None and time.monotonic() < deadline:
        route = private_route()
        if route is not None:
            forwards_to_installer = route.get("TCPForward") == target.removeprefix("tcp://")
            if forwards_to_installer and route.get("ProxyProtocol") == 1:
                return
            raise SystemExit("Port 443 does not forward client addresses to this installer.")

        time.sleep(0.25)
    raise SystemExit("Tailscale could not start the private HTTPS route.")


def stop(signum, frame):
    raise SystemExit(128 + signum)
