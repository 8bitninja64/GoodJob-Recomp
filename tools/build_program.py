#!/usr/bin/env python3
"""Builds the player's program, with nothing of the game in it.

    python tools/build_program.py [--out build/program] [--test]

Result: <out>/GoodJob(.exe) and <out>/setup with what `GoodJob --prepare` needs (docs/LAUNCHER.md). The packaging
scripts (tools/package.ps1, tools/package_linux.sh) add the rest. Needs what tools/build.py needs, and Zig 0.17.1.
"""
from __future__ import annotations

import argparse
import hashlib
import os
import re
import shutil
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from build import ROOT, find_zig, kirikae_source, prepare_kirikae, run, toolchain_env  # noqa: E402

WINDOWS = os.name == "nt"
# Of Zig, the setup uses the compiler for LLVM's language and the linker. Those need only these files.
ZIG_FILES = ("LICENSE", "lib/std/std.zig")


TARGET = "x86_64-pc-windows-msvc" if WINDOWS else "x86_64-unknown-linux-gnu"

RESOURCES = """1 ICON "{icon}"
1 VERSIONINFO
FILEVERSION {numbers}
PRODUCTVERSION {numbers}
FILEOS 0x40004
FILETYPE 1
{{
  BLOCK "StringFileInfo"
  {{
    BLOCK "040904b0"
    {{
      VALUE "FileDescription", "Good Job!"
      VALUE "ProductName", "Good Job! (unofficial PC port)"
      VALUE "FileVersion", "{version}"
      VALUE "ProductVersion", "{version}"
      VALUE "OriginalFilename", "GoodJob.exe"
    }}
  }}
  BLOCK "VarFileInfo"
  {{
    VALUE "Translation", 0x409, 1200
  }}
}}
"""


def version() -> str:
    text = (ROOT / "program" / "Cargo.toml.in").read_text(encoding="utf-8")
    return re.search(r'^version = "([\d.]+)"', text, re.M).group(1)


def as_toml(p: Path) -> str:
    return str(p.resolve()).replace("\\", "/")


def fill(template: Path, out: Path, values: dict) -> None:
    text = template.read_text(encoding="utf-8")
    for key, path in values.items():
        text = text.replace("{" + key + "}", as_toml(path))
    out.parent.mkdir(parents=True, exist_ok=True)
    if not out.exists() or out.read_text(encoding="utf-8") != text:
        out.write_text(text, encoding="utf-8")


def setup_id(crates: Path, files: list[Path]) -> str:
    """Names everything the game code is made with: another id makes players' code again."""
    sources = [p for name in ("a64", "loader", "recomp") for p in (crates / name / "src").rglob("*.rs")]
    sources += [crates / "rt" / "src" / f"{n}.rs" for n in ("abi", "cpu", "mem")] + files
    total = hashlib.sha256()
    for name, data in sorted((p.name, p.read_bytes().replace(b"\r\n", b"\n")) for p in sources):
        total.update(name.encode() + b"\0" + hashlib.sha256(data).digest())
    return total.hexdigest()[:16]


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", default=str(ROOT / "build" / "program"))
    ap.add_argument("--zig", default="", help="folder of Zig 0.17.1 (default: found as in tools/build.py)")
    ap.add_argument("--test", action="store_true", help="run the tests of the program and the plugin instead")
    a = ap.parse_args()
    out = Path(a.out).resolve()
    env = toolchain_env()
    src = kirikae_source()
    prepare_kirikae(src)
    crates = src / "crates"
    fill(ROOT / "plugin" / "Cargo.toml.in", out / "cargo" / "plugin" / "Cargo.toml", {"src": ROOT / "plugin" / "src", "rt": crates / "rt"})
    fill(ROOT / "program" / "Cargo.toml.in", out / "cargo" / "program" / "Cargo.toml",
         {"program": ROOT / "program", "plugin": out / "cargo" / "plugin", "crates": crates})
    manifest = out / "cargo" / "program" / "Cargo.toml"
    lock = ROOT / "program" / "Cargo.lock"
    if lock.exists():
        shutil.copyfile(lock, manifest.with_name("Cargo.lock"))

    zig = Path(a.zig) / ("zig.exe" if WINDOWS else "zig") if a.zig else Path(find_zig() or sys.exit("Zig 0.17.1 is missing: --zig <folder>"))
    zig_cache = Path(env["CARGO_TARGET_DIR"]) / "zig-cache"
    env.setdefault("ZIG_GLOBAL_CACHE_DIR", str(zig_cache))
    env.setdefault("ZIG_LOCAL_CACHE_DIR", str(zig_cache))
    if a.test:
        run(["cargo", "test", "--release", "--manifest-path", manifest, "-p", "goodjob", "-p", "goodjob-plugin"], env=env)
        return 0

    # No folder names of this PC in the program, and on Windows no Visual C++ runtime to install.
    places = {Path(env["CARGO_TARGET_DIR"]): "target", ROOT: "goodjob", src: "kirikae", Path(env.get("CARGO_HOME", Path.home() / ".cargo")): "cargo", out: "build"}
    flags = [f"--remap-path-prefix={path}={name}" for path, name in places.items()]
    if WINDOWS:
        flags += ["-C", "target-feature=+crt-static"]
        rc = out / "goodjob.rc"
        rc.write_text(RESOURCES.format(icon=as_toml(ROOT / "assets" / "icon" / "goodjob.ico"), version=version(),
                                       numbers=version().replace(".", ",") + ",0"), encoding="utf-8")
        run([zig, "rc", "/:auto-includes", "none", "/:no-preprocess", rc, out / "goodjob.res"], env=env)
        env["GOODJOB_RESOURCES"] = str(out / "goodjob.res")
    env["CARGO_ENCODED_RUSTFLAGS"] = "\x1f".join(flags)
    # A target of its own also keeps the flags away from the developer builds' cache.
    run(["cargo", "build", "--release", "--target", TARGET, "--manifest-path", manifest], env=env)
    made = manifest.with_name("Cargo.lock")
    if not lock.exists() or lock.read_bytes() != made.read_bytes():
        shutil.copyfile(made, lock)
    name = "GoodJob.exe" if WINDOWS else "GoodJob"
    shutil.copy2(Path(env["CARGO_TARGET_DIR"]) / TARGET / "release" / name, out / name)

    setup = out / "setup"
    setup.mkdir(parents=True, exist_ok=True)
    glue = setup / ("glue.obj" if WINDOWS else "glue.o")
    target = "x86_64-windows-msvc" if WINDOWS else "x86_64-linux-gnu"
    run([zig, "cc", "-c", "-O2", "-fPIC" if not WINDOWS else "-fno-ident", "-fno-stack-protector", "-target", target, "-mcpu=x86_64",
         ROOT / "setup" / "glue.c", "-o", glue], env=env)
    parts = [ROOT / "patches" / "goodjob.words", ROOT / "profiles" / "goodjob.hot", ROOT / "profiles" / "goodjob.profile"]
    for p in parts:
        shutil.copyfile(p, setup / p.name)
    for part in (zig.name, *ZIG_FILES):
        (setup / "zig" / part).parent.mkdir(parents=True, exist_ok=True)
        if not (setup / "zig" / part).exists():
            shutil.copy2(zig.parent / part, setup / "zig" / part)
    ident = setup_id(crates, parts + [ROOT / "setup" / "glue.c", ROOT / "program" / "src" / "prepare.rs"])
    (setup / "setup-id.txt").write_bytes(f"recompiler {ident}\nzig 0.17.1\n".encode())
    print(out / name)
    return 0


if __name__ == "__main__":
    sys.exit(main())
