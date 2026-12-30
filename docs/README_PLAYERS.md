# Good Job! for PC (unofficial)

Good Job! (Nintendo Switch, 2020) as a native program for Windows and Linux, made by static recompilation.

**You need your own copy of the game**, version 1.0.0 without an update. No game files, no game code and no pictures of
the game are in this download: the first setup makes them from your copy, on your PC. Nothing is downloaded for that.

## What you need

| | |
| --- | --- |
| System | Windows 10 or 11, 64-bit; or x86-64 Linux with glibc 2.31 or newer (Ubuntu 20.04, Debian 11, SteamOS 3) |
| Graphics | Vulkan 1.3 with a current driver |
| Memory | 8 GB |
| Disk | 1 GB, and 1 GB more during the first setup |

On Linux the game needs ALSA (`libasound.so.2`). The launcher needs glibc 2.35 or newer (Ubuntu 22.04, Debian 12), OpenGL and
fontconfig, as on every desktop; without it, set up as under "Without the launcher".

## Install

1. Unpack the download into a folder of its own, not into Program Files.
2. Unpack your copy of the game, so that you have one folder with `exefs` and `romfs` in it. `exefs` holds `main`,
   `main.npdm`, `rtld`, `sdk` and `subsdk0`. Tools that open the file you dumped from your own console with your own
   console's keys can do this; this program does not, and asks for no keys.
3. Start `GoodJob.exe` (Linux: `GoodJob`). The Good Job! Launcher opens.
4. Choose that folder. The launcher makes the game's code from it, once: about two minutes on an 8-core PC, longer on
   smaller ones. Your copy is not changed and not needed afterwards.
5. Play.

Everything stays in the program's folder: settings in `goodjob.cfg`; saves, game code and game data in `user`. That
folder is made from your copy: keep it to yourself. The launcher can update the program; settings and saves stay.

**Windows** may warn about an unknown publisher, because the program is not signed: More info > Run anyway.

**Linux, archive**: `tar -xf GoodJob-linux-x64.tar.xz`. **AppImage**: make it executable and start it. An AppImage
cannot be changed, so the first start puts the program into `~/.local/share/GoodJob` (another place: `GOODJOB_HOME`) and
runs it there; a newer image updates that folder, an older one leaves it alone. To remove the game delete the image and
that folder; your saves are in its `user` folder.

**Another PC, another processor**: the game code is made for the processor of your PC. After a change the launcher asks
for the setup again.

## Playing

| Keyboard | |
| --- | --- |
| W A S D | move |
| Z X C V | A B X Y |
| Enter, Backspace | Plus, Minus |
| F1 | settings |
| F11 or Alt+Enter | full screen |

Controllers: Xbox, PlayStation, Nintendo, 8BitDo and others. Press any button to join. **F1**, the **Home/Guide**
button or **both sticks pressed in** opens the settings, which are the launcher's, too; so does **Recomp Options** in the
game's own Settings. All buttons and keys can be changed there. Exit Game and Open launcher are in the same menu.

The Switch runs the game at 30 frames per second in 1080p, and so does this program until you choose more: the launcher
has presets under Graphics. The game's speed does not change.

## Without the launcher

The game does not need it. In a terminal, in the program's folder:

```
GoodJob --prepare --game="folder with exefs and romfs"
GoodJob
```

Remove `launcher.exe` (Linux: `launcher`), or set `GOODJOB_NO_LAUNCHER=1`, to start the game directly.

## If something goes wrong

- **The setup says a file is not from Good Job! 1.0.0**: the copy is another version, has an update merged in, or was changed.
- **The game does not start**: update the graphics driver. `logs/goodjob.log` says more.
- **It is slow**: choose the Performance preset. Close other programs; the game needs a fast processor more than a fast
  graphics card.

## Licence

This program is MIT licensed (`LICENSE`). The parts by others are listed in `licenses/README.md`; the launcher is Recomp
Hub (GPL-3.0-or-later). *Good Job!* is © Nintendo / Paladin Studios. This is an unofficial fan project, not
affiliated with or endorsed by either.
