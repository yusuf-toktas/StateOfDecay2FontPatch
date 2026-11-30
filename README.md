# SoD2 Font Patch

**English** · [Türkçe](#türkçe)

State of Decay 2's fonts have no Turkish ğ ş ı İ and lack most other accented letters, so fan translations show empty boxes or mixed fonts. This tool adds all of **Latin Extended-A** plus Romanian ș ț to the game's own interface fonts, drawn in each font's style.

Covered languages include Turkish, Polish, Czech, Slovak, Romanian, Hungarian, Croatian, Slovenian, Latvian, Lithuanian, Esperanto, Maltese and Welsh.

## Why a tool instead of a ready-made pak

The game's fonts (Helvetica Neue, Chunkfive) are commercial, so a patched copy can't be shared. The tool builds the patch on your computer from your own game files and installs it as `Saved/Paks/zzz-SoD2-Font-Patch_P.pak`. Nothing else in the game is changed.

## Usage

1. Start the game once so its `Saved` folder exists, then close it.
2. Run `sod2-font-patch.exe` (double-click is fine). It finds the Steam or Epic install and the `Saved` folder by itself.
3. Run it again after a game update.

Options: `--game <game folder>`, `--saved <Saved folder>`, `--remove` (uninstall).

The same patch is built into [SoD2 Mod Manager](https://github.com/yusuf-toktas/StateOfDecay2ModManager) under *Settings → Language support*; use one or the other.

## How it works

- Reads the game's paks (State of Decay 2's custom pak version `0x10003`, LZ4 blocks) and finds the font assets.
- Unpacks each font from its `.ubulk` (chunked zlib), adds the missing letters and points the `.uasset` bulk data header at the new data.
- New letters are composites of the font's own letters and accents. An accent the font lacks is cut from one of its accented letters (the cedilla below the c of ç) or drawn to the font's stroke weight (breve, macron). Existing letters are left as they are; TrueType fonts keep their hinting, CFF fonts are converted to TrueType.
- Writes an uncompressed pak in the game's own format.

## Building

`cargo build --release` (stable Rust). `cargo test` runs the format tests and, when the game is installed in the default Steam folder, builds the whole patch from it.

## Limits

- Only Latin-script letters; it doesn't translate the game. Cyrillic, Greek and CJK need real glyph design (the game's official Russian and Chinese already use the engine's fallback fonts).
- Not added: Ŋ ŋ ĸ ŉ Ĳ ĳ ſ.

## License

[Apache License 2.0](LICENSE). Not affiliated with or endorsed by Undead Labs or Microsoft.

---

## Türkçe

State of Decay 2'nin fontlarında Türkçe ğ ş ı İ ve diğer aksanlı harflerin çoğu yok; bu yüzden çevirilerde boş kutular ya da karışık fontlar görünür. Bu araç, Latin Genişletilmiş-A'nın tamamını ve Rumence ș ț harflerini oyunun kendi arayüz fontlarına, her fontun kendi stilinde ekler.

Oyunun fontları ticari olduğu için hazır yamalı dosya paylaşılamaz. Araç yamayı sizin bilgisayarınızda, sizin oyun dosyalarınızdan oluşturur ve `Saved/Paks/zzz-SoD2-Font-Patch_P.pak` olarak kurar.

1. Oyunu bir kez açıp kapatın (`Saved` klasörü oluşsun).
2. `sod2-font-patch.exe` dosyasını çalıştırın (çift tıklamak yeterli).
3. Oyun güncellendikten sonra yeniden çalıştırın.

Kaldırmak için: `sod2-font-patch.exe --remove`. Aynı yama [SoD2 Mod Manager](https://github.com/yusuf-toktas/StateOfDecay2ModManager) içinde *Ayarlar → Dil desteği* altında da var; ikisinden birini kullanın.
