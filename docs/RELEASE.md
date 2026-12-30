# Making a release

Nothing here runs by itself: there is no release workflow, and publishing is the owner's step.

1. Version in `program/Cargo.toml.in`, and a chapter with the same number in `CHANGELOG.md`.
2. Windows: `python tools/package.py`. Then in Linux or WSL: `tools/package_linux.sh` (it also makes the AppImage).
3. Test all three files from a new folder with a space, brackets and an umlaut in its name: launcher, first setup, a
   level, exit; then unpack over the version before it: saves, settings and game code must stay.
4. `sha256sum dist/GoodJob-*` goes into the release text.
5. Publish: tag `v<version>` on the tested commit, a GitHub release with exactly these three files:
   `GoodJob-windows-x64.zip`, `GoodJob-linux-x64.tar.xz` and `GoodJob-linux-x64.AppImage`. The launcher looks for the
   first two, reads the version from the tag and compares it with `GoodJob --version`. A release marked as a pre-release
   reaches only players who chose the experimental channel.
6. Update from the version before it through the launcher, once.

The launcher can only see releases of a public repository.
