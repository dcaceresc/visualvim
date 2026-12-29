# Install into a disposable directory. Never modify the user's PATH or profile.
#Requires -Version 7.0
param([Parameter(Mandatory)][string]$Destination)
$ErrorActionPreference = 'Stop'
if ((-not $IsWindows -and -not $IsLinux) -or [Runtime.InteropServices.RuntimeInformation]::ProcessArchitecture -ne 'X64') {
    throw 'CI supports Windows and Linux x64.'
}
$root = (New-Item -ItemType Directory -Path $Destination).FullName
function Install-CiArchive([string]$Release, [string]$File, [string]$Hash, [string]$Bin) {
    $archive = Join-Path $root $File
    Invoke-WebRequest "https://github.com/$Release/$File" -OutFile $archive -MaximumRetryCount 2
    if ((Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash -ne $Hash) {
        throw "SHA-256 mismatch for $File"
    }
    if ($IsWindows) {
        Expand-Archive -LiteralPath $archive -DestinationPath $root
    } else {
        tar -xzf $archive -C $root
        if ($LASTEXITCODE) { throw "Could not extract $File" }
    }
    $dir = (Resolve-Path -LiteralPath (Join-Path $root $Bin)).Path
    $env:PATH = $dir + [IO.Path]::PathSeparator + $env:PATH
    if ($env:GITHUB_PATH) { Add-Content -LiteralPath $env:GITHUB_PATH -Value $dir }
}

$nvim = 'neovim/neovim/releases/download/v0.13.0'
$rg = 'BurntSushi/ripgrep/releases/download/16.0.0'
$debugger = 'Samsung/netcoredbg/releases/download/3.2.0-1092'
if ($IsWindows) {
    Install-CiArchive $nvim nvim-win64.zip 9d740f043722c2c400d36d8ca3fd2e56b8b4438c2dc52e4070111a91194537b8 nvim-win64/bin
    Install-CiArchive $rg ripgrep-16.0.0-x86_64-pc-windows-msvc.zip f418ae83e63046a94a7b5f3a44bf3a169f66e689164856ecee02547131c73931 ripgrep-16.0.0-x86_64-pc-windows-msvc
    Install-CiArchive $debugger netcoredbg-win64.zip 3c410a45fa502415203a94fcb88654af65bf8e3dac158a5527a722e7a6b9274a netcoredbg
} else {
    Install-CiArchive $nvim nvim-linux-x86_64.tar.gz c5729f72f4e1928b5a986237f6b9e0751471724734389c3d6110dab857a805a0 nvim-linux-x86_64/bin
    Install-CiArchive $rg ripgrep-16.0.0-x86_64-unknown-linux-musl.tar.gz 54268ab4643c00a290a29b0086066d64b3f56236dd805ec64629a86f9bd29fd0 ripgrep-16.0.0-x86_64-unknown-linux-musl
    Install-CiArchive $debugger netcoredbg-linux-amd64.tar.gz 080eb3b2d2152465f599d3b33d1ee6e747794e11cc0a3773ec689f5e5f2c5afa netcoredbg
}
