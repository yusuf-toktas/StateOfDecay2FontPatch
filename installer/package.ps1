# Packs the release exe into dist\<version>\SoD2FontPatch-<version>-windows-x64.zip and writes
# dist\<version>\SHA256SUMS.txt. Run after `cargo build --release --locked`.
Set-Location (Split-Path $PSScriptRoot)
$v = (Select-String -Path Cargo.toml -Pattern '^version = "(.+)"').Matches[0].Groups[1].Value
$out = "dist\$v"
New-Item -ItemType Directory -Force $out | Out-Null
$zip = "$out\SoD2FontPatch-$v-windows-x64.zip"
Remove-Item $zip -ErrorAction SilentlyContinue
Compress-Archive -Path target\release\sod2-font-patch.exe, README.md, LICENSE, THIRD_PARTY_NOTICES.md, PRIVACY.md -DestinationPath $zip
$lines = Get-ChildItem $out -File | Where-Object Name -ne 'SHA256SUMS.txt' | Sort-Object Name |
  ForEach-Object { '{0}  {1}' -f (Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLower(), $_.Name }
[IO.File]::WriteAllText((Join-Path (Resolve-Path $out) 'SHA256SUMS.txt'), (($lines -join "`n") + "`n"))
$lines
