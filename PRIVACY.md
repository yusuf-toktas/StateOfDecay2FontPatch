# Privacy

SoD2 Font Patch makes **no network connections at all**: no telemetry, no update checks, nothing is sent anywhere.

## What it reads and writes

| What | Where |
|---|---|
| Reads | The game's `.pak` files in `<game folder>/StateOfDecay2/Content/Paks` (to find the font assets), Steam's `libraryfolders.vdf` (to find the game) |
| Writes | One file: `<Saved folder>/Paks/zzz-SoD2-Font-Patch_P.pak` (first as `…_P.pak.tmp`, then renamed) |
| Deletes | Only that file, and only with `--remove` |

The `Saved` folder is `%LOCALAPPDATA%\StateOfDecay2\Saved` on Windows and the Proton prefix of the game on Linux, unless you pass `--saved`. Nothing else is read, written or stored; the tool keeps no settings.
