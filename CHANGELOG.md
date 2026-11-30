# Changelog

## [1.0.1] - 2026-12-01

Security and distribution update; the patch itself is unchanged.

### Changed
- The patch is written to a temporary file and renamed, so the game never sees a half-written pak (for example if the tool is interrupted).
- The pak reader refuses entries over 1 GiB, so a damaged game file can't make it allocate huge amounts of memory.
- The Windows exe carries version information (product, publisher, copyright, version).

### Added
- Linux build (`SoD2FontPatch-<version>-linux-x64.tar.gz`) next to the Windows zip.
- Releases built by GitHub Actions with `SHA256SUMS.txt`, a CycloneDX SBOM and signed build-provenance and SBOM attestations; Authenticode signing through SignPath, ready to switch on.
- CI: tests on Windows and Linux, RustSec audit, gitleaks secret scan, dependency review, Dependabot. Pinned Rust toolchain.
- `SECURITY.md`, `PRIVACY.md`, `CODE_SIGNING_POLICY.md`, `THIRD_PARTY_NOTICES.md` and this changelog.

## [1.0.0] - 2026-11-30

First release: adds Turkish and all of Latin Extended-A (plus Romanian ș ț) to State of Decay 2's interface fonts, built from the player's own game files.

[1.0.1]: https://github.com/yusuf-toktas/StateOfDecay2FontPatch/releases/tag/v1.0.1
[1.0.0]: https://github.com/yusuf-toktas/StateOfDecay2FontPatch/releases/tag/v1.0.0
