"""Build Windows + Linux x64 on Windows. Publish only with --publish."""
import argparse
import hashlib
import io
import json
import os
from pathlib import Path
import shutil
import subprocess
import tarfile
import tomllib
import urllib.request
import zipfile

ROOT = Path(__file__).resolve().parent
os.chdir(ROOT)
TARGET = Path(os.environ.get("CARGO_TARGET_DIR", "target")).resolve()
CACHE = TARGET / "release-inputs"
LINUX = "x86_64-unknown-linux-gnu"
REPO = "acrawford0000/IIDX-Controller"
VERSION = tomllib.loads(Path("Cargo.toml").read_text())["package"]["version"]
TAG = "v" + VERSION
OUT = TARGET / "dist" / TAG
SDL = "SDL2-2.32.10"
DEBS = {
    "g/gcc-12/libgcc-s1_12.2.0-14+deb12u1_amd64.deb":
        "3016e62cb4b7cd8038822870601f5ed131befe942774d0f745622cc77d8a88f7",
    "libs/libsdl2/libsdl2-2.0-0_2.26.5+dfsg-1_amd64.deb":
        "9f97f2ccf78573d5327ba34c9553952520f9d4da5af2b390d919eabdac69c546",
    "g/glibc/libc6-dev_2.36-9+deb12u14_amd64.deb":
        "0218fc2befcd784c1b0c6292c0a137ce89fad054efaa579ad083bee0f2c01aae",
    "g/glibc/libc6_2.36-9+deb12u14_amd64.deb":
        "ba4f88f73dbc3ae9055f3c20f4523bfdbaf1ad13ff95e258924f77d20b4fbedf",
}


def run(*args):
    subprocess.run(args, check=True)


def output(*args):
    return subprocess.check_output(args, text=True, encoding="utf8").strip()


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def download(url, checksum):
    path = CACHE / url.split("/")[-1]
    if not path.exists():
        with urllib.request.urlopen(url, timeout=90) as response:
            data = response.read()
        if hashlib.sha256(data).hexdigest() != checksum:
            raise SystemExit(f"Unexpected checksum from {url}")
        path.write_bytes(data)
    if digest(path) != checksum:
        raise SystemExit(f"Corrupt cache entry: {path}")
    return path


def windows_sdl():
    archive = download(
        "https://github.com/libsdl-org/SDL/releases/download/release-2.32.10/SDL2-devel-2.32.10-VC.zip",
        "af347939395a58b365846aaea27391e69f9ec9d4dd650d6ac40802159b418a6e",
    )
    with zipfile.ZipFile(archive) as z:
        for name in ("SDL2.lib", "SDL2.dll"):
            (CACHE / name).write_bytes(z.read(f"{SDL}/lib/x64/{name}"))
    os.environ["LIB"] = str(CACHE) + os.pathsep + os.environ.get("LIB", "")
    (TARGET / "release").mkdir(exist_ok=True)
    shutil.copy2(CACHE / "SDL2.dll", TARGET / "release")


def deb_payload(path):
    # Debian archives contain an ar header followed by 60-byte member headers.
    with path.open("rb") as stream:
        if stream.read(8) != b"!<arch>\n":
            raise ValueError(path)
        while header := stream.read(60):
            size = int(header[48:58])
            if header.startswith(b"data.tar"):
                return io.BytesIO(stream.read(size))
            stream.seek(size + size % 2, 1)
    raise ValueError(path)


def linux_sysroot():
    root = CACHE / "debian12"
    root.mkdir(exist_ok=True)
    needed = {"Scrt1.o", "crti.o", "crtn.o", "libc_nonshared.a",
              "ld-linux-x86-64.so.2", "libc.so.6", "libm.so.6",
              "libgcc_s.so.1", "libSDL2-2.0.so.0.2600.5"}
    for package, checksum in DEBS.items():
        path = download("https://deb.debian.org/debian/pool/main/" + package, checksum)
        with tarfile.open(fileobj=deb_payload(path)) as tar:
            for member in tar:
                name = Path(member.name).name
                if member.isfile() and name in needed:
                    (root / name).write_bytes(tar.extractfile(member).read())
                    needed.remove(name)
    if needed:
        raise SystemExit(f"Missing Linux objects: {needed}")
    # Windows checkouts cannot assume support for Unix library symlinks.
    libs = dict.fromkeys(["dl", "pthread", "util", "rt"], "libc.so.6")
    libs.update(c="libc.so.6 libc_nonshared.a AS_NEEDED ( ld-linux-x86-64.so.2 )",
                m="libm.so.6", gcc_s="libgcc_s.so.1", SDL2="libSDL2-2.0.so.0.2600.5")
    for name, lib in libs.items():
        (root / f"lib{name}.so").write_text(f"GROUP ( {lib} )")
    return root.as_posix()


def build():
    CACHE.mkdir(parents=True, exist_ok=True)
    windows_sdl()
    root = linux_sysroot()
    run("cargo", "fmt", "--check")
    for extra in ([], ["--target", LINUX]):
        run("cargo", "clippy", "--locked", "--release", "--no-deps", *extra, "--", "-D", "warnings")
    run("cargo", "test", "--release", "--locked")
    run("cargo", "build", "--release", "--locked")
    run("cargo", "rustc", "--release", "--locked", "--target", LINUX, "--",
        "-C", "linker=rust-lld", "-C", "linker-flavor=ld.lld", "-L", "native=" + root,
        "-C", f"link-arg={root}/Scrt1.o", "-C", f"link-arg={root}/crti.o",
        "-C", f"link-arg={root}/crtn.o", "-C", "link-arg=--dynamic-linker=/lib64/ld-linux-x86-64.so.2",
        "-C", "link-arg=--as-needed")


def package(commit):
    OUT.mkdir(parents=True, exist_ok=True)
    win = OUT / "PawDeck-Windows-x64.zip"
    linux = OUT / "PawDeck-Linux-x64.tar.gz"
    source = OUT / "PawDeck-source.zip"
    sums = OUT / "SHA256SUMS.txt"
    docs = [Path(name) for name in ("README.md", "ThirdParty.txt", "SDL2-LICENSE.txt", "Chen.gif", "benchmark.py")]
    exe = TARGET / "release" / "pawdeck.exe"
    elf = TARGET / LINUX / "release" / "pawdeck"
    if not exe.read_bytes().startswith(b"MZ") or not elf.read_bytes().startswith(b"\x7fELF\x02"):
        raise SystemExit("Unexpected executable format")
    with zipfile.ZipFile(win, "w", zipfile.ZIP_DEFLATED) as z:
        for path in [*docs, exe, CACHE / "SDL2.dll"]:
            z.write(path, "PawDeck/" + path.name)
    with tarfile.open(linux, "w:gz") as tar:
        for path in [*docs, elf]:
            info = tar.gettarinfo(str(path), "PawDeck/" + path.name)
            info.mode = 0o755 if path == elf else 0o644
            with path.open("rb") as stream:
                tar.addfile(info, stream)
    run("git", "archive", "--format=zip", "--prefix=PawDeck/", "-o", source, commit)
    for path in (source, win):
        with zipfile.ZipFile(path) as z:
            if z.testzip() is not None:
                raise SystemExit(f"Corrupt ZIP: {path}")
    with tarfile.open(linux) as tar:
        member = tar.getmember("PawDeck/pawdeck")
        if member.mode != 0o755 or tar.extractfile(member).read() != elf.read_bytes():
            raise SystemExit("Linux archive validation failed")
    assets = [win, linux, source]
    sums.write_bytes("".join(f"{digest(p)}  {p.name}\n" for p in assets).encode())
    print(OUT, flush=True)
    return [*assets, sums]


def check_tree():
    if output("git", "status", "--porcelain"):
        raise SystemExit("Commit your changes before packaging so source matches binaries.")
    return output("git", "rev-parse", "HEAD")


def check_remote(commit):
    head = output("gh", "api", f"repos/{REPO}/commits/main", "--jq", ".sha")
    if head != commit:
        raise SystemExit("Push the release commit to main before publishing.")
    refs = json.loads(output("gh", "api", f"repos/{REPO}/git/matching-refs/tags/{TAG}"))
    if any(ref["ref"] == f"refs/tags/{TAG}" for ref in refs):
        raise SystemExit(f"Tag {TAG} already exists. Use a new version.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--publish", action="store_true", help="Publish the committed main build on GitHub")
    parser.add_argument("--notes", type=Path, help="Markdown release notes (otherwise generated by GitHub)")
    args = parser.parse_args()
    if args.notes and not args.notes.is_file():
        parser.error("Notes file does not exist")
    commit = check_tree()
    if args.publish:
        check_remote(commit)
    build()
    assets = package(commit)
    if check_tree() != commit:
        raise SystemExit("Checkout changed during build")
    if args.publish:
        check_remote(commit)
        notes = ["--notes-file", args.notes] if args.notes else ["--generate-notes"]
        run("gh", "release", "create", TAG, "--repo", REPO, "--target", commit,
            "--title", f"PawDeck {TAG}", *notes, *assets)
        release = json.loads(output("gh", "api", f"repos/{REPO}/releases/tags/{TAG}"))
        remote = {a["name"]: a["digest"] for a in release["assets"]}
        if release["draft"] or remote != {a.name: "sha256:" + digest(a) for a in assets}:
            raise SystemExit("Release verification failed")
        print("Verified", release["html_url"])


if __name__ == "__main__":
    main()

