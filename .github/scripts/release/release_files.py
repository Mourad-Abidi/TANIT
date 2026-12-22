#!/usr/bin/env python3
"""The files a TANIT release must carry. Add or remove a package here and nowhere else.

    release_files.py list <tag> <numeric-version>
    release_files.py assemble <tag> <numeric-version> <cargo-version> <src-dir> <dst-dir>

assemble renames the packaging scripts' tanit-<cargo-version>-* outputs to TANIT-<X>-* (X is the
tag without its "v"), adds the version-less copies, writes SHA256SUMS.txt, and fails if any
required file is missing or empty. Outputs that are not listed here are not published.
"""
import hashlib
import os
import shutil
import sys

SUMS = "SHA256SUMS.txt"


def table():
    """(name after "TANIT-", also published without the version)"""
    rows = []
    for arch in ("x86_64", "aarch64"):
        rows += [(f"linux-{arch}.{e}", True) for e in ("AppImage", "deb", "flatpak", "pkg.tar.zst", "rpm", "snap")]
        rows += [(f"linux-{arch}.{e}", False) for e in ("AppImage.zsync", "tar.gz")]
    for arch in ("x64", "x86", "arm64"):
        rows += [(f"windows-{arch}.msi", True), (f"windows-{arch}-portable.zip", True)]
        rows += [(f"windows-{arch}.pdb.zip", False)]
    rows += [("windows-policy-templates.zip", False), ("freebsd-x86_64.tar.gz", False)]
    rows += [(f"macos-{arch}.dmg", True) for arch in ("aarch64", "universal", "x86_64")]
    return rows


CLI = (
    [f"linux-{a}.tar.gz" for a in ("x86_64", "aarch64")]
    + [f"windows-{a}.zip" for a in ("x64", "x86", "arm64")]
    + [f"macos-{a}.zip" for a in ("aarch64", "x86_64")]
    + ["freebsd-x86_64.tar.gz"]
)


def expected(x: str, numeric: str):
    """Every published name except SHA256SUMS.txt. A wheel's version must be PEP 440, which
    "Alpha1.0" is not (pip rejects it), so the wheel alone carries the numeric version."""
    names = []
    for rest, alias in table():
        names.append(f"TANIT-{x}-{rest}")
        if alias:
            names.append(f"TANIT-{rest}")
    names += [f"TANIT-cli-{x}-{rest}" for rest in CLI]
    names += [f"TANIT-web-{x}.zip", f"TANIT-{numeric}-py3-none-any.whl"]
    return sorted(names)


def release_name(raw: str, x: str, cargo: str) -> str:
    for old, new in ((f"tanit-cli-{cargo}-", f"TANIT-cli-{x}-"), (f"tanit-web-{cargo}.", f"TANIT-web-{x}."),
                     (f"tanit-{cargo}-", f"TANIT-{x}-")):
        if raw.startswith(old):
            return new + raw[len(old):]
    return raw


def retarget_zsync(path: str, old: str, new: str) -> None:
    """The .zsync header names the AppImage it updates to; rename it along with the file."""
    with open(path, "rb") as f:
        head, sep, body = f.read().partition(b"\n\n")
    lines = [l.replace(old.encode(), new.encode()) if l.startswith((b"Filename:", b"URL:")) else l
             for l in head.split(b"\n")]
    with open(path, "wb") as f:
        f.write(b"\n".join(lines) + sep + body)


def assemble(tag: str, numeric: str, cargo: str, src: str, dst: str) -> int:
    x = tag[1:]
    want = expected(x, numeric)
    os.makedirs(dst, exist_ok=True)
    for raw in sorted(os.listdir(src)):
        name = release_name(raw, x, cargo)
        if name not in want:
            print(f"not published: {raw}")
            continue
        out = os.path.join(dst, name)
        shutil.copyfile(os.path.join(src, raw), out)
        if name.endswith(".AppImage.zsync"):
            retarget_zsync(out, raw[: -len(".zsync")], name[: -len(".zsync")])
    for rest, alias in table():
        versioned = os.path.join(dst, f"TANIT-{x}-{rest}")
        if alias and os.path.isfile(versioned):
            shutil.copyfile(versioned, os.path.join(dst, f"TANIT-{rest}"))
    missing = [n for n in want if not os.path.isfile(os.path.join(dst, n)) or not os.path.getsize(os.path.join(dst, n))]
    if missing:
        print(f"::error::{len(missing)} of {len(want)} release files are missing:")
        print("\n".join(f"  {n}" for n in missing))
        return 1
    with open(os.path.join(dst, SUMS), "w", encoding="utf-8", newline="\n") as f:
        for n in want:
            with open(os.path.join(dst, n), "rb") as a:
                f.write(f"{hashlib.file_digest(a, 'sha256').hexdigest()}  {n}\n")
    print(f"{len(want)} files + {SUMS} ready")
    return 0


if __name__ == "__main__":
    cmd, *args = sys.argv[1:] or [""]
    if cmd == "list" and len(args) == 2:
        print("\n".join(expected(args[0][1:], args[1]) + [SUMS]))
    elif cmd == "assemble" and len(args) == 5:
        sys.exit(assemble(*args))
    else:
        sys.exit(__doc__)
