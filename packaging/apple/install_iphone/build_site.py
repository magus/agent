import hashlib
import io
import pathlib
import plistlib
import stat
import urllib.parse
import zipfile


def build_site(app, *, host):
    info = plistlib.loads((app / "Info.plist").read_bytes())
    if info.get("CFBundleIdentifier") != "com.iamnoah.agent":
        raise SystemExit("Expected the signed com.iamnoah.agent app.")

    icon = (app / "Agent60x60@2x.png").read_bytes()
    package = _verified_ipa(app, executable=info["CFBundleExecutable"])

    # Every build has a different URL even when its bundle version stays the same.
    digest = hashlib.sha256(package).hexdigest()[:16]
    ipa_path = f"/agent/{digest}/Agent.ipa"
    manifest_path = f"/agent/{digest}/manifest.plist"
    base = f"https://{host}"
    metadata = {
        "bundle-identifier": info["CFBundleIdentifier"],
        "bundle-version": info["CFBundleVersion"],
        "kind": "software",
        "title": info["CFBundleName"],
    }
    assets = [
        {"kind": "software-package", "url": base + ipa_path},
        {"kind": "display-image", "url": f"{base}/icon.png", "needs-shine": False},
        {"kind": "full-size-image", "url": f"{base}/icon.png", "needs-shine": False},
    ]
    manifest = plistlib.dumps({"items": [{"metadata": metadata, "assets": assets}]})

    template = pathlib.Path(__file__).with_name("index.html").read_text()
    if template.count('href="INSTALL_LINK"') != 1:
        raise SystemExit("Expected one Install Agent link in index.html.")

    url = urllib.parse.quote(base + manifest_path, safe="")
    link = f"itms-services://?action=download-manifest&amp;url={url}"
    page = template.replace("INSTALL_LINK", link)

    details = f"{len(package):,} bytes, SHA-256 prefix {digest}"
    print(f"Verified Agent.ipa against the signed app ({details}).", flush=True)
    return {
        "/": ("text/html; charset=utf-8", page.encode()),
        "/icon.png": ("image/png", icon),
        manifest_path: ("text/xml", manifest),
        ipa_path: ("application/octet-stream", package),
    }


def _verified_ipa(app, *, executable):
    prefix = "Payload/Agent.app/"
    file_by_name = {}
    for path in sorted(app.rglob("*")):
        if path.is_file():
            name = prefix + path.relative_to(app).as_posix()
            file_by_name[name] = path

    buffer = io.BytesIO()
    with zipfile.ZipFile(buffer, mode="w", compression=zipfile.ZIP_DEFLATED) as archive:
        for name, path in file_by_name.items():
            archive.write(path, arcname=name)

    # Read back every file while the signed build is still locked.
    with zipfile.ZipFile(buffer) as archive:
        if sorted(archive.namelist()) != sorted(file_by_name):
            raise SystemExit("The files in Agent.ipa differ from the signed app.")

        binary = prefix + executable
        if binary not in file_by_name:
            raise SystemExit(f"Agent.ipa is missing {binary}.")
        mode = archive.getinfo(binary).external_attr >> 16
        if not (mode & stat.S_IXUSR):
            raise SystemExit(f"Agent.ipa needs an executable at {binary}.")

        for name, path in file_by_name.items():
            if archive.read(name) != path.read_bytes():
                raise SystemExit(f"Agent.ipa does not match the signed app at {name}.")

    return buffer.getvalue()
