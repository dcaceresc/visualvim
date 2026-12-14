$ErrorActionPreference = 'Stop'
$usage = 'Uso: visualvim [carpeta | archivo] [-- argumentos de Neovim]'
if ($args.Count -and $args[0] -in '--help', '-h') {
    Write-Output $usage
    exit 0
}

$target = '.'
$index = 0
if ($args.Count -and $args[0] -ne '--') {
    $target = $args[0]
    $index++
}
$forward = @()
if ($index -lt $args.Count) {
    if ($args[$index] -ne '--') {
        [Console]::Error.WriteLine($usage)
        exit 2
    }
    $forward = @($args | Select-Object -Skip ($index + 1))
}

$item = Get-Item -LiteralPath $target -ErrorAction SilentlyContinue
if ($null -eq $item -or $item.PSProvider.Name -ne 'FileSystem') {
    [Console]::Error.WriteLine('Indica una carpeta o un archivo existente.')
    exit 2
}
$nvim = Get-Command nvim.exe -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
if ($null -eq $nvim) {
    [Console]::Error.WriteLine('VisualVim requiere Neovim 0.12 o posterior.')
    exit 127
}

$previousApp = $env:NVIM_APPNAME
$env:NVIM_APPNAME = 'visualvim'
$workspace = $item.FullName
if (-not $item.PSIsContainer) {
    $workspace = $item.DirectoryName
    $forward += @('--', $item.FullName)
}

Push-Location -LiteralPath $workspace
try {
    $init = Join-Path (Split-Path -Parent $PSScriptRoot) 'init.lua'
    & $nvim.Source -u $init @forward
    $exitCode = $LASTEXITCODE
} finally {
    Pop-Location
    $env:NVIM_APPNAME = $previousApp
}
exit $exitCode
