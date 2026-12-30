#!/usr/bin/env python3
"""Builds the program and packs a release for the system this runs on, WITHOUT anything of the game.

    python tools/package.py [--work build/package]

Windows: dist/GoodJob-windows-x64.zip. Linux: dist/GoodJob-linux-x64.tar.xz; run it through tools/package_linux.sh,
which uses a system old enough for the result to work on others. The folder itself stays in <work>/GoodJob, from
which tools/package_appimage.sh makes the AppImage. Nothing is uploaded.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tarfile
import urllib.request
import zipfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from build import ROOT, kirikae_source, run, toolchain_env  # noqa: E402
from build_program import TARGET, WINDOWS, version  # noqa: E402

HUB = "https://github.com/8bitninja64/recomp-hub/releases/download/v0.4.0/"
ZIG = "https://ziglang.org/download/0.17.1/"
# Pinned: file name -> (address, SHA-256).
DOWNLOADS = {
    "zig-x86_64-windows-0.17.1.zip": (ZIG, "b03f477a1943673e02aca0f570e8030dffd536ce1f45cbc4d3326ec31159562e"),
    "zig-x86_64-linux-0.17.1.tar.xz": (ZIG, "3581863e3cbcfd0fce0efc682ce7e9e93da96668a977791d356a26d2a7e9b17a"),
    "recomp-hub-0.4.0-windows-x64.zip": (HUB, "06fc9f382a86d9eac14049611c36470e80dbce06c890f97dca5cd34a306ca0e9"),
    "recomp-hub-0.4.0-linux-x64.tar.gz": (HUB, "193cfeffaf2aa39e2afa104cef235047b990d697c83fdfb671dbd8f6068af281"),
    "SDL3-3.4.22-win32-x64.zip": ("https://github.com/libsdl-org/SDL/releases/download/release-3.4.22/",
                                  "274a51d063f1e66dc4a529af80e52e5f9de382be3f045b84f0560d76b277f417"),
    "gamecontrollerdb.txt": ("https://raw.githubusercontent.com/mdqinc/SDL_GameControllerDB/7593c5fe37f730b9a0dba7f60e1cb2d22ee6e4de/",
                             "5156e1b381397ae7d06644d28967668fa9efa17fa3764a0d78d9761a6006c61d"),
}
SDL3_DLL = "6cffcf8abea2d0368ac7685e1e9bdf02a4f8d02bc33f623801f5898de70c9aa1"
# Everything a release may hold: a file that matches nothing here stops the script.
ALLOWED = [re.compile(p) for p in (
    r"GoodJob(\.exe)?", r"launcher(\.exe)?", r"SDL3\.dll", r"libSDL3\.so\.0", r"gamecontrollerdb\.txt", r"recomp-hub\.toml",
    r"(README|CHANGELOG)\.md", r"LICENSE", r"LICENSE-launcher\.txt", r"THIRD_PARTY_NOTICES\.txt", r"licenses/[\w.-]+\.(txt|md)",
    r"setup/goodjob\.(words|hot|profile)", r"setup/glue\.(obj|o)", r"setup/setup-id\.txt", r"setup/zig/(zig(\.exe)?|LICENSE|lib/std/std\.zig)")]
# SHA-256 of nothing of the game may appear, and none of these at the start of a file: NSO, NRO/NPDM, PFS0, UnityFS, IL2CPP metadata.
GAME_MAGIC = (b"NSO0", b"META", b"PFS0", b"HFS0", b"UnityFS", b"\xaf\x1b\xb1\xfa", b"\x89PNG", b"\xff\xd8\xff")


def fetch(folder: Path, name: str) -> Path:
    base, want = DOWNLOADS[name]
    file = folder / name
    if not file.exists():
        folder.mkdir(parents=True, exist_ok=True)
        print("downloading", base + name, flush=True)
        part = file.with_name(name + ".part")
        with urllib.request.urlopen(base + name) as r, open(part, "wb") as f:
            shutil.copyfileobj(r, f)
        part.replace(file)
    if hashlib.sha256(file.read_bytes()).hexdigest() != want:
        sys.exit(f"{file} does not match its SHA-256: delete it and run again")
    return file


def member(archive: Path, name: str) -> bytes:
    """One file of an archive, by its name without the archive's own top folder."""
    if archive.suffix == ".zip":
        with zipfile.ZipFile(archive) as z:
            return z.read(next(n for n in z.namelist() if n == name or n.split("/", 1)[-1] == name))
    with tarfile.open(archive) as t:
        return t.extractfile(next(m for m in t if m.name.removeprefix("./").split("/", 1)[-1] == name)).read()


def unpack_zig(archive: Path, folder: Path) -> Path:
    out = folder / archive.name.removesuffix(".zip").removesuffix(".tar.xz")
    if not out.exists():
        tmp = folder / "zig.new"
        shutil.rmtree(tmp, ignore_errors=True)
        if archive.suffix == ".zip":
            with zipfile.ZipFile(archive) as z:
                z.extractall(tmp)
        else:
            with tarfile.open(archive) as t:
                t.extractall(tmp)
        (tmp / out.name).rename(out)
        tmp.rmdir()
    return out


def rust_licences(manifest: Path, env: dict) -> str:
    """The licences of every Rust package in the program."""
    r = subprocess.run([shutil.which("cargo", path=env["PATH"]), "metadata", "--format-version", "1", "--offline", "--filter-platform", TARGET,
                        "--manifest-path", str(manifest)], env=env, capture_output=True, check=True)
    meta = json.loads(r.stdout)
    packages = {p["id"]: p for p in meta["packages"]}
    nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}
    todo, used = [meta["resolve"]["root"]], set()
    while todo:
        ident = todo.pop()
        if ident in used:
            continue
        used.add(ident)
        todo += [d["pkg"] for d in nodes[ident]["deps"] if any(k["kind"] is None for k in d["dep_kinds"])]
    names, texts = [], {}
    for p in sorted((packages[i] for i in used if packages[i]["source"]), key=lambda p: (p["name"], p["version"])):
        name = f"{p['name']} {p['version']}"
        names.append(f"{name}: {p['license'] or 'see its text'}{' - ' + p['repository'] if p['repository'] else ''}")
        for f in sorted(Path(p["manifest_path"]).parent.iterdir()):
            if f.is_file() and re.match(r"(?i)(licen[sc]e|copying|copyright|notice|unlicense)", f.name):
                text = f.read_text(encoding="utf-8", errors="replace").replace("\r\n", "\n").strip()
                texts.setdefault(text, []).append(f"{name} ({f.name})")
    out = ["The Rust packages in GoodJob, with the licences their authors chose, then the texts that come with them.", "", *names]
    for text, who in texts.items():
        out += ["", "=" * 100, ", ".join(who), "", text]
    return "\n".join(out) + "\n"


def check(out: Path) -> None:
    """Nothing taken or made from the game, no leftovers and no name of this PC may be in the package."""
    home = Path.home().name.encode()
    for p in sorted(out.rglob("*")):
        rel = p.relative_to(out).as_posix()
        if p.is_symlink():
            sys.exit(f"a link in the package: {rel}")
        if p.is_dir():
            continue
        if not any(a.fullmatch(rel) for a in ALLOWED):
            sys.exit(f"game data or build leftovers in the package: {rel}")
        data = p.read_bytes()
        if data.startswith(GAME_MAGIC):
            sys.exit(f"this looks like a file of the game: {rel}")
        if rel.startswith("GoodJob") and home != b"root" and (b"\\Users\\" + home in data or b"/home/" + home in data):
            sys.exit(f"{rel} names a folder of this PC")


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--work", default=str(ROOT / "build" / "package"))
    ap.add_argument("--dist", default=str(ROOT / "dist"))
    ap.add_argument("--downloads", default="", help="folder of the pinned downloads (default: <work>/downloads)")
    a = ap.parse_args()
    work, dist = Path(a.work).resolve(), Path(a.dist).resolve()
    downloads = Path(a.downloads).resolve() if a.downloads else work / "downloads"
    out, program = work / "GoodJob", work / "program"
    system = "windows" if WINDOWS else "linux"
    zig_archive = fetch(downloads, f"zig-x86_64-{system}-0.17.1" + (".zip" if WINDOWS else ".tar.xz"))
    hub = fetch(downloads, f"recomp-hub-0.4.0-{system}-x64" + (".zip" if WINDOWS else ".tar.gz"))
    zig = unpack_zig(zig_archive, work)
    run([sys.executable, ROOT / "tools" / "build_program.py", "--out", program, "--zig", zig])

    shutil.rmtree(out, ignore_errors=True)
    (out / "licenses").mkdir(parents=True)

    def put(name: str, data: bytes, executable: bool = False) -> None:
        (out / name).parent.mkdir(parents=True, exist_ok=True)
        (out / name).write_bytes(data)
        (out / name).chmod(0o755 if executable else 0o644)

    exe = ".exe" if WINDOWS else ""
    put("GoodJob" + exe, (program / ("GoodJob" + exe)).read_bytes(), True)
    if not WINDOWS:
        run(["strip", "--strip-unneeded", out / "GoodJob"])
    for p in (program / "setup").rglob("*"):
        if p.is_file():
            put(p.relative_to(program).as_posix(), p.read_bytes(), p.stem == "zig" and p.suffix in ("", ".exe"))

    # The launcher: an unmodified release of Recomp Hub under another file name.
    put("launcher" + exe, member(hub, "recomp-hub" + exe), True)
    put("LICENSE-launcher.txt", member(hub, "LICENSE"))
    put("THIRD_PARTY_NOTICES.txt", member(hub, "THIRD_PARTY_NOTICES.txt"))
    put("recomp-hub.toml", (ROOT / "recomp-hub.toml").read_bytes().replace(b"\r\n", b"\n"))

    if WINDOWS:
        # Taken from the official archive before, or now.
        sdl = downloads / "SDL3.dll"
        if not sdl.exists():
            sdl.write_bytes(member(fetch(downloads, "SDL3-3.4.22-win32-x64.zip"), "SDL3.dll"))
        if hashlib.sha256(sdl.read_bytes()).hexdigest() != SDL3_DLL:
            sys.exit(f"{sdl} does not match its SHA-256: delete it and run again")
        put("SDL3.dll", sdl.read_bytes())
    else:
        put("libSDL3.so.0", Path("/usr/lib/x86_64-linux-gnu/libSDL3.so.0").read_bytes())
    put("gamecontrollerdb.txt", fetch(downloads, "gamecontrollerdb.txt").read_bytes())

    text = {"README.md": "docs/README_PLAYERS.md", "CHANGELOG.md": "CHANGELOG.md", "LICENSE": "LICENSE", "licenses/README.md": "docs/THIRD_PARTY.md",
            "licenses/sdl3.txt": "licenses/sdl3.txt", "licenses/dejavu.txt": "licenses/dejavu.txt"}
    for name, source in text.items():
        put(name, (ROOT / source).read_bytes().replace(b"\r\n", b"\n"))
    kirikae = kirikae_source()
    for name in ("MIT", "APACHE"):
        put(f"licenses/kirikae-{name}.txt", (kirikae / f"LICENSE-{name}").read_bytes().replace(b"\r\n", b"\n"))
    put("licenses/zig.txt", member(zig_archive, "LICENSE"))
    put("licenses/rust-packages.txt", rust_licences(program / "cargo" / "program" / "Cargo.toml", toolchain_env()).encode())

    check(out)
    dist.mkdir(parents=True, exist_ok=True)
    files = sorted(p for p in out.rglob("*") if p.is_file())
    file = dist / ("GoodJob-windows-x64.zip" if WINDOWS else "GoodJob-linux-x64.tar.xz")
    part = file.with_name("part-" + file.name)
    if WINDOWS:
        with zipfile.ZipFile(part, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
            for p in files:
                z.write(p, "GoodJob/" + p.relative_to(out).as_posix())
    else:
        def owner(m: tarfile.TarInfo) -> tarfile.TarInfo:
            m.uid = m.gid = 0
            m.uname = m.gname = "root"
            return m
        raw = work / "GoodJob.tar"
        with tarfile.open(raw, "w") as t:
            t.add(out, "GoodJob", filter=owner)
        with open(part, "wb") as f:
            subprocess.run(["xz", "-T0", "-6", "-c", str(raw)], stdout=f, check=True)
        raw.unlink()
    os.replace(part, file)
    print(f"packaged {file} ({file.stat().st_size / 1e6:.1f} MB, Good Job! {version()}, {len(files)} files)")
    print("sha256", hashlib.sha256(file.read_bytes()).hexdigest())
    return 0


if __name__ == "__main__":
    sys.exit(main())
