#!/usr/bin/env python3
"""One-command build of the Good Job! native port.

    python tools/build.py --game <folder with exefs/ and romfs/>  [--out build/game]

Steps:
  1. get Kirikae at the pinned commit (KIRIKAE_SRC, or ../_Tools/kirikae, or a clone in external/kirikae)
  2. apply patches/kirikae/*.patch (if any) to that checkout
  3. build the kirikae recompiler
  4. recompile the game's ExeFS with the Good Job plugin into <out>/game.exe

Needs Git, Python 3, Rust (cargo) and, on Windows, the MSVC build tools. If cargo is not on PATH and
../_Tools/rust exists, that toolchain is used.
"""
import argparse
import hashlib
import os
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TOOLS = ROOT.parent / "_Tools"
KIRIKAE_URL = "https://github.com/Cor3Duo/kirikae.git"
KIRIKAE_COMMIT = (ROOT / "tools" / "kirikae.commit").read_text().strip()


def run(cmd, **kw):
    cmd = [str(c) for c in cmd]
    env = kw.get("env")
    if env is not None:  # Windows looks programs up in our own PATH, not the child's
        cmd[0] = shutil.which(cmd[0], path=env["PATH"]) or cmd[0]
    print("+", " ".join(cmd), flush=True)
    subprocess.run(cmd, check=True, **kw)


def toolchain_env() -> dict:
    env = dict(os.environ)
    if shutil.which("cargo") is None and (TOOLS / "rust" / "cargo" / "bin").exists():
        env["RUSTUP_HOME"] = str(TOOLS / "rust" / "rustup")
        env["CARGO_HOME"] = str(TOOLS / "rust" / "cargo")
        env["PATH"] = str(TOOLS / "rust" / "cargo" / "bin") + os.pathsep + env["PATH"]
    # A short target folder: the MSVC linker fails on paths over 260 characters.
    env.setdefault("CARGO_TARGET_DIR", str(TOOLS / "kt") if TOOLS.exists() else str(ROOT / "build" / "target"))
    return env


def kirikae_source() -> Path:
    for cand in (os.environ.get("KIRIKAE_SRC"), TOOLS / "kirikae", ROOT / "external" / "kirikae"):
        if cand and (Path(cand) / "Cargo.toml").exists():
            return Path(cand)
    dst = ROOT / "external" / "kirikae"
    run(["git", "clone", KIRIKAE_URL, dst])
    return dst


def prepare_kirikae(src: Path) -> None:
    head = subprocess.run(["git", "-C", src, "rev-parse", "HEAD"], capture_output=True, text=True).stdout.strip()
    if not head.startswith(KIRIKAE_COMMIT):
        dirty = subprocess.run(["git", "-C", src, "status", "--porcelain"], capture_output=True, text=True).stdout
        if dirty.strip():
            sys.exit(f"{src} has local changes and is not at {KIRIKAE_COMMIT}; commit or stash them first")
        run(["git", "-C", src, "fetch", "origin"])
        run(["git", "-C", src, "checkout", KIRIKAE_COMMIT])
    patches = sorted((ROOT / "patches" / "kirikae").glob("*.patch"))
    marker = src / ".git" / "goodjob-patches"
    want = "\n".join(f"{p.name} {hashlib.sha256(p.read_bytes()).hexdigest()}" for p in patches)
    def tree_hash() -> str:
        diff = subprocess.run(["git", "-C", src, "diff"], capture_output=True).stdout
        return hashlib.sha256(diff).hexdigest()

    if marker.exists():
        old_want, _, old_tree = marker.read_text().rpartition("\ntree ")
        if old_want != want and old_tree == tree_hash():
            # Untouched since we patched it, with an older patch: back to the pinned commit, patch again.
            run(["git", "-C", src, "checkout", "--", "."])
            # `checkout` keeps files the older patch had added; this patch brings its own copies of them.
            for patch in patches:
                lines = patch.read_text(encoding="utf-8").splitlines()
                for at, line in enumerate(lines):
                    if line.startswith("new file mode "):
                        (src / lines[at - 1].rsplit(" b/", 1)[1]).unlink(missing_ok=True)
    for patch in patches:
        check = subprocess.run(["git", "-C", src, "apply", "--check", patch], capture_output=True)
        if check.returncode == 0:
            run(["git", "-C", src, "apply", patch])
        else:
            rev = subprocess.run(["git", "-C", src, "apply", "--check", "--reverse", patch], capture_output=True)
            if rev.returncode != 0:
                sys.exit(f"patch {patch.name} applies neither forward nor in reverse to {src}: it has other changes. "
                         f"Save them, then `git -C \"{src}\" checkout -- .` and build again.")
    marker.write_text(want + "\ntree " + tree_hash())


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--game", default=str(ROOT / "private" / "game"), help="folder with exefs/ and romfs/")
    ap.add_argument("--out", default=str(ROOT / "private" / "kk"))
    ap.add_argument("--profile", default="", help="profile of interpreted code (default: all runs merged)")
    ap.add_argument("--no-plugin", action="store_true")
    ap.add_argument("--slow-regs", action="store_true",
                    help="keep guest registers in memory (Kirikae without --fast-regs); the default --fast-regs is ~15%% faster")
    ap.add_argument("--memory", choices=["direct", "unmasked", "masked"], default=os.environ.get("KIRIKAE_MEMORY", "direct"),
                    help="how recompiled code reaches guest memory: direct (default, ~8%% faster than masked) uses guest "
                         "addresses as they are; masked keeps every address inside guest memory, to isolate faults")
    ap.add_argument("--fp", choices=["fast", "exact"], default=os.environ.get("KIRIKAE_FP", "fast"),
                    help="float arithmetic: fast (default) differs from the Switch only for results that round up to the "
                         "smallest normal number (about 1e-38), which stay instead of becoming zero; exact has no difference")
    a = ap.parse_args()

    env = toolchain_env()
    src = kirikae_source()
    prepare_kirikae(src)
    run(["cargo", "build", "--release", "-p", "kirikae"], cwd=src, env=env)
    kirikae = Path(env["CARGO_TARGET_DIR"]) / "release" / ("kirikae.exe" if os.name == "nt" else "kirikae")
    env["KIRIKAE_RUNTIME"] = str(src / "crates" / "rt")
    cmd = [kirikae, "build", a.game, "-o", a.out]
    profile = a.profile
    if not profile:
        sys.path.insert(0, str(ROOT / "tools"))
        from merge_profiles import merge
        profile = str(merge())
    if profile:
        cmd += ["--profile", profile]
    if not a.no_plugin and (ROOT / "plugin" / "Cargo.toml.in").exists():
        plugin = Path(a.out).resolve() / "goodjob-plugin"
        plugin.mkdir(parents=True, exist_ok=True)
        template = (ROOT / "plugin" / "Cargo.toml.in").read_text()
        as_toml = lambda p: str(p).replace("\\", "/")
        (plugin / "Cargo.toml").write_text(template.replace("{src}", as_toml(ROOT / "plugin" / "src")).replace("{rt}", as_toml(src.resolve() / "crates" / "rt")))
        cmd += ["--plugin", plugin]
    if not a.slow_regs:
        cmd.append("--fast-regs")
    cmd += ["--memory", a.memory, "--fp", a.fp]
    cmd += ["--patch", ROOT / "patches" / "goodjob.words"]
    hot = ROOT / "profiles" / "goodjob.hot"
    if hot.exists():
        # Hot functions first and together in game.exe: fewer iTLB/cache misses.
        cmd += ["--hot", hot]
    run(cmd, env=env)
    return 0


if __name__ == "__main__":
    sys.exit(main())
