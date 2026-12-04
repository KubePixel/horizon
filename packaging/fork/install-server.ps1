# Installs the KubePixel fork's horizon-server (docs/fork-installer.md) on Windows x64 from the archive that
# sits beside this script: no download, no network needed. An UNOFFICIAL fork of Horizon; use is at your own risk.
#
#   .\install.ps1                      # into %LOCALAPPDATA%\HorizonKubePixel
#   .\install.ps1 -Dir D:\HorizonServer
#
# The layout is upstream's (docs/server.md): releases go to <Dir>\releases\<tag>, <Dir>\current points at the
# one in use, <Dir>\bin (added to your PATH) holds horizon-server.cmd and horizon-prepare.cmd. The game files you
# prepare from your own Minecraft stay in <Dir>\game-files across updates. No Mojang file is in this archive and
# none is downloaded. No admin rights. `horizon-server update` later reads releases of the fork's repository.
param(
    [string]$Dir = (Join-Path $env:LOCALAPPDATA "HorizonKubePixel")
)
$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"

# The fork's release public keys, base64 (written by tools/package_fork_release.py from packaging/fork/kubepixel.env).
$ReleaseKeys = @("@RELEASE_KEYS@" -split ",")
$Here = Split-Path -Parent $MyInvocation.MyCommand.Path
$Release = Get-Content -Raw -LiteralPath (Join-Path $Here "release.json") | ConvertFrom-Json
$Tag = $Release.tag
$Asset = $Release.asset
if ($Tag -notmatch "^v[0-9][0-9A-Za-z.+-]*$" -or $Asset -notmatch "^[A-Za-z0-9._-]+$") { throw "release.json names no game release" }
$Zip = Join-Path $Here $Asset
$Sums = Join-Path $Here "SHA256SUMS"
$Sigs = Join-Path $Here "SHA256SUMS.sig"
foreach ($File in $Zip, $Sums, $Sigs) {
    if (-not (Test-Path -LiteralPath $File -PathType Leaf)) { throw "$File is missing: run this script from the unpacked server archive" }
}

# The first OpenSSL 3 on the PATH or in Git for Windows (Windows itself can't check Ed25519).
function Find-OpenSsl {
    $Candidates = @()
    $OnPath = Get-Command openssl -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($OnPath) { $Candidates += $OnPath.Source }
    $Git = Get-Command git -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($Git) {
        $Folder = Split-Path $Git.Source
        foreach ($Up in 1, 2) {
            $Folder = Split-Path $Folder
            if (-not $Folder) { break }
            foreach ($Sub in "usr\bin\openssl.exe", "mingw64\bin\openssl.exe") {
                $Path = Join-Path $Folder $Sub
                if (Test-Path -LiteralPath $Path -PathType Leaf) { $Candidates += $Path }
            }
        }
    }
    foreach ($Path in $Candidates) {
        $ErrorActionPreference = "Continue"
        $Said = (& $Path version 2>$null | Select-Object -First 1)
        $ErrorActionPreference = "Stop"
        if ("$Said" -match "^OpenSSL ([3-9]|[1-9][0-9])\.") { return $Path }
    }
    return $null
}

$Tmp = Join-Path ([IO.Path]::GetTempPath()) ("horizon-install-" + [Guid]::NewGuid())
New-Item -ItemType Directory -Path $Tmp | Out-Null
try {
    # The checksum: the archive must be the file the signed SHA256SUMS lists.
    $Expect = $null
    foreach ($Line in [IO.File]::ReadAllLines($Sums)) {
        if ($Line -match "^([0-9a-fA-F]{64}) [ *](.+)$" -and $Matches[2] -eq $Asset) { $Expect = $Matches[1]; break }
    }
    if (-not $Expect) { throw "SHA256SUMS doesn't list ${Asset}: not installed" }
    $Got = (Get-FileHash -Algorithm SHA256 -LiteralPath $Zip).Hash.ToLowerInvariant()
    if ($Got -ne $Expect.ToLowerInvariant()) { throw "$Asset doesn't match SHA256SUMS (got $Got, expected $Expect): not installed" }

    # The signature, as in upstream's install.ps1: one base64 Ed25519 signature per line of SHA256SUMS.sig over
    # "horizon release <tag>\n" + SHA256SUMS.
    $OpenSsl = Find-OpenSsl
    if (-not $OpenSsl) {
        Write-Host "Note: OpenSSL 3 isn't installed (Git for Windows includes it), so the release signature was not checked; the archive matches SHA256SUMS."
    } else {
        $Message = Join-Path $Tmp "message"
        [IO.File]::WriteAllBytes($Message, [byte[]]([Text.Encoding]::ASCII.GetBytes("horizon release $Tag`n") + [IO.File]::ReadAllBytes($Sums)))
        $KeyDer = Join-Path $Tmp "key.der"
        $Signature = Join-Path $Tmp "signature"
        $Signed = $false
        foreach ($Key in $ReleaseKeys) {
            $Prefix = [byte[]](0x30, 0x2a, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x03, 0x21, 0x00)
            [IO.File]::WriteAllBytes($KeyDer, [byte[]]($Prefix + [Convert]::FromBase64String($Key)))
            foreach ($Line in [IO.File]::ReadAllLines($Sigs)) {
                if (-not $Line.Trim()) { continue }
                try { [IO.File]::WriteAllBytes($Signature, [Convert]::FromBase64String($Line.Trim())) } catch { continue }
                $ErrorActionPreference = "Continue"
                & $OpenSsl pkeyutl -verify -rawin -pubin -keyform DER -inkey $KeyDer -in $Message -sigfile $Signature 2>&1 | Out-Null
                if ($LASTEXITCODE -eq 0) { $Signed = $true }
                $ErrorActionPreference = "Stop"
            }
        }
        if (-not $Signed) { throw "$Tag's SHA256SUMS signature doesn't match the fork's release key: not installed." }
        Write-Host "Release signature OK (KubePixel fork release key)."
    }

    $Unpacked = Join-Path $Tmp "x"
    Expand-Archive -LiteralPath $Zip -DestinationPath $Unpacked
    $Server = Get-ChildItem -Path $Unpacked -Recurse -Filter "horizon-server.exe" | Select-Object -First 1
    if (-not $Server) { throw "$Asset holds no horizon-server.exe" }

    $Releases = Join-Path $Dir "releases"
    $GameFiles = Join-Path $Dir "game-files\horizon-client"
    $Bin = Join-Path $Dir "bin"
    New-Item -ItemType Directory -Force -Path $Releases, $GameFiles, $Bin | Out-Null
    $Target = Join-Path $Releases $Tag
    if (Test-Path $Target) { Remove-Item -Recurse -Force $Target }
    Move-Item -Path $Server.Directory.FullName -Destination $Target
    # Prepared game files live outside the release, so updates and rollbacks keep them. Junctions need no admin rights.
    $Local = Join-Path $Target ".local"
    New-Item -ItemType Directory -Force -Path $Local | Out-Null
    New-Item -ItemType Junction -Path (Join-Path $Local "horizon-client") -Target $GameFiles | Out-Null
    $Current = Join-Path $Dir "current"
    if (Test-Path $Current) { (Get-Item $Current).Delete() }
    New-Item -ItemType Junction -Path $Current -Target $Target | Out-Null
    foreach ($Tool in "horizon-server", "horizon-prepare") {
        Set-Content -Path (Join-Path $Bin "$Tool.cmd") -Encoding ASCII -Value "@`"$Current\$Tool.exe`" %*"
    }
    if (-not $env:HORIZON_FORK_NO_PATH) {
        $UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
        if (-not (($UserPath -split ";") -contains $Bin)) {
            [Environment]::SetEnvironmentVariable("Path", ($UserPath.TrimEnd(";") + ";" + $Bin).TrimStart(";"), "User")
            Write-Host "Added $Bin to your PATH: open a new terminal to use it."
        }
    }
    Write-Host "Installed the KubePixel fork of Horizon $Tag in $Target."
    if (-not (Get-ChildItem -Path $GameFiles -ErrorAction SilentlyContinue)) {
        Write-Host "Next, prepare the game files from your own Minecraft 26.3 (it needs Java 25 and the game installed"
        Write-Host "once by the official launcher; see docs/server.md):"
        Write-Host "  horizon-prepare --prepare --server-jar C:\path\to\server.jar"
    }
    Write-Host "Then set up a server: mkdir my-server; cd my-server; horizon-server init"
} finally {
    try { Remove-Item -Recurse -Force $Tmp -ErrorAction Stop } catch { }
}
