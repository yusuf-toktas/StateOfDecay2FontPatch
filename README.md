# SoD2 Font Patch

**English** · [Türkçe](#türkçe)

State of Decay 2's fonts have no Turkish ğ ş ı İ and lack most other accented letters, so fan translations show empty boxes or mixed fonts. This tool adds all of **Latin Extended-A** plus Romanian ș ț to the game's own interface fonts, drawn in each font's style.

Covered languages include Turkish, Polish, Czech, Slovak, Romanian, Hungarian, Croatian, Slovenian, Latvian, Lithuanian, Esperanto, Maltese and Welsh.

<p align="center">
  <b>Join Our Official Community</b>
  <br>
  <i>Built by Survivors, for Survivors.</i>
</p>

<p align="center">
  <a href="https://discord.gg/64E36QMmmN">
    <img src="https://img.shields.io/badge/Discord-Survivor%20Forge-5865F2?style=for-the-badge&logo=discord&logoColor=white" alt="Join Survivor Forge on Discord">
  </a>
</p>

## Why a tool instead of a ready-made pak

The game's fonts (Helvetica Neue, Chunkfive) are commercial, so a patched copy can't be shared. The tool builds the patch on your computer from your own game files and installs it as `Saved/Paks/zzz-SoD2-Font-Patch_P.pak`. Nothing else in the game is changed.

## Download

Get the latest version from [Releases](https://github.com/yusuf-toktas/StateOfDecay2FontPatch/releases/latest):

| System | File |
|---|---|
| Windows 10/11 (64-bit) | `SoD2FontPatch-<version>-windows-x64.zip` |
| Linux (Steam with Proton) | `SoD2FontPatch-<version>-linux-x64.tar.gz` |

The files are built by GitHub Actions from this repository and come with `SHA256SUMS.txt`, an SBOM and signed build attestations: `sha256sum -c SHA256SUMS.txt --ignore-missing` or `gh attestation verify <file> --repo yusuf-toktas/StateOfDecay2FontPatch`. The Windows exe is not code-signed yet ([code signing policy](CODE_SIGNING_POLICY.md)), so SmartScreen may warn: *More info* → *Run anyway*.

## Usage

1. Start the game once so its `Saved` folder exists, then close it.
2. Run `sod2-font-patch.exe` (double-click is fine) or, on Linux, `./sod2-font-patch` in a terminal. It finds the Steam or Epic install and the `Saved` folder by itself.
3. Run it again after a game update.

Options: `--game <game folder>`, `--saved <Saved folder>`, `--remove` (uninstall).

The same patch is built into [SoD2 Mod Manager](https://github.com/yusuf-toktas/StateOfDecay2ModManager) under *Settings → Language support*; use one or the other.

## How it works

- Reads the game's paks (State of Decay 2's custom pak version `0x10003`, LZ4 blocks) and finds the font assets.
- Unpacks each font from its `.ubulk` (chunked zlib), adds the missing letters and points the `.uasset` bulk data header at the new data.
- New letters are composites of the font's own letters and accents. An accent the font lacks is cut from one of its accented letters (the cedilla below the c of ç) or drawn to the font's stroke weight (breve, macron). Existing letters are left as they are; TrueType fonts keep their hinting, CFF fonts are converted to TrueType.
- Writes an uncompressed pak in the game's own format.

## Security and privacy

The tool makes no network connections and needs no administrator rights. It reads the game's pak files and writes a single file, `Saved/Paks/zzz-SoD2-Font-Patch_P.pak` ([PRIVACY.md](PRIVACY.md)). Reporting problems: [SECURITY.md](SECURITY.md). Licenses of the components: [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). Changes: [CHANGELOG.md](CHANGELOG.md).

## Building

`cargo build --release --locked` (the Rust version is pinned in `rust-toolchain.toml`). `cargo test` runs the format tests and, when the game is installed in the default Steam folder, builds the whole patch from it. `installer/package.ps1` packs the Windows zip into `dist/<version>/`. Official releases are built by [GitHub Actions](.github/workflows/release.yml).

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
2. `sod2-font-patch.exe` dosyasını çalıştırın (çift tıklamak yeterli); Linux'ta terminalde `./sod2-font-patch`.
3. Oyun güncellendikten sonra yeniden çalıştırın.

Araç hiçbir ağ bağlantısı kurmaz ve yönetici izni istemez. İndirmeler GitHub Actions ile derlenir; `SHA256SUMS.txt` ve imzalı derleme kanıtlarıyla doğrulanabilir. Kaldırmak için: `sod2-font-patch.exe --remove`. Aynı yama [SoD2 Mod Manager](https://github.com/yusuf-toktas/StateOfDecay2ModManager) içinde *Ayarlar → Dil desteği* altında da var; ikisinden birini kullanın.
