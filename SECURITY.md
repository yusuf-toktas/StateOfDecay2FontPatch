# Security policy

## Supported versions

Only the latest release gets fixes.

## Reporting a vulnerability

Please report security problems privately: **[Report a vulnerability](https://github.com/yusuf-toktas/StateOfDecay2FontPatch/security/advisories/new)** (Security tab). Don't open a public issue for them. You'll get an answer within seven days.

## Design

- No network access, no elevated rights, no installer: the tool only reads the game's pak files and writes one pak into the game's `Saved/Paks` folder ([PRIVACY.md](PRIVACY.md)).
- The pak reader checks every offset and size against the file and refuses entries over 1 GiB, so a damaged pak can't make it read out of bounds or allocate huge amounts of memory. LZ4 data is decoded with `lz4_flex`'s safe decoder.
- The patch is written to a temporary file next to the target and then renamed, so the game never sees a half-written file.
- Fonts are parsed and rebuilt with the [fontations](https://github.com/googlefonts/fontations) crates (`skrifa`, `write-fonts`), written in safe Rust.

## Build and release integrity

- Releases are built by GitHub Actions on GitHub-hosted runners from a version tag ([release.yml](.github/workflows/release.yml)) with the Rust toolchain and `Cargo.lock` pinned.
- Every push runs the tests on Windows and Linux, a RustSec dependency audit and a secret scan; third-party actions are pinned to commit SHAs.
- Each release has `SHA256SUMS.txt`, a CycloneDX SBOM and signed build-provenance and SBOM attestations:

  ```sh
  sha256sum -c SHA256SUMS.txt --ignore-missing
  gh attestation verify SoD2FontPatch-<version>-windows-x64.zip --repo yusuf-toktas/StateOfDecay2FontPatch
  ```
- Windows code signing: see [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md).
