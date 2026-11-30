# Code signing policy

## Status

**Releases up to and including 1.0.1 are not code-signed.** The project is applying, together with [SoD2 Mod Manager](https://github.com/yusuf-toktas/StateOfDecay2ModManager), to the [SignPath Foundation](https://signpath.org) open-source program. The release workflow is ready: once accepted, every Windows release is signed automatically and this page will say:

> Free code signing provided by [SignPath.io](https://about.signpath.io), certificate by [SignPath Foundation](https://signpath.org)

## What gets signed

`sod2-font-patch.exe` (Authenticode, SHA-256, RFC 3161 timestamp). The Linux binary is covered by `SHA256SUMS.txt` and the signed build-provenance attestations.

## How signing works

- Only files built by the [release workflow](.github/workflows/release.yml) on GitHub-hosted runners from a version tag are signed; SignPath verifies their origin before signing.
- Every release is approved by hand by an approver.
- The key stays in SignPath's hardware security module; no certificate, key or token is stored in this repository.
- Product name, version and publisher are set in the exe and enforced by [`.signpath/artifact-configurations/exe.xml`](.signpath/artifact-configurations/exe.xml); the workflow checks the signature and timestamp before publishing.

## Team

| Role | Members |
|---|---|
| Committers and reviewers | [yusuf-toktas](https://github.com/yusuf-toktas) |
| Approvers | [yusuf-toktas](https://github.com/yusuf-toktas) |

All members must use multi-factor authentication for GitHub and SignPath.

## Privacy

This program will not transfer any information to other networked systems unless specifically requested by the user or the person installing or operating it. It makes no network connections at all ([PRIVACY.md](PRIVACY.md)).

## Verify a download

```powershell
Get-AuthenticodeSignature .\sod2-font-patch.exe | Format-List Status, SignerCertificate, TimeStamperCertificate   # once releases are signed
Get-FileHash .\SoD2FontPatch-1.0.1-windows-x64.zip -Algorithm SHA256   # compare with SHA256SUMS.txt
gh attestation verify .\SoD2FontPatch-1.0.1-windows-x64.zip --repo yusuf-toktas/StateOfDecay2FontPatch
```
