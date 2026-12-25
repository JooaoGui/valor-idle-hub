[CmdletBinding()]
param([string]$ExecutablePath, [switch]$Economico)

$ErrorActionPreference = 'Stop'
if (-not $ExecutablePath) {
    if ($Economico) {
        $candidates = @((Join-Path $PSScriptRoot 'target/economico/valor-idle-hub-economico.exe'))
    } else {
        $candidates = @(
            (Join-Path $PSScriptRoot 'valor-idle-hub.exe'),
            (Join-Path $PSScriptRoot 'target/visual/x86_64-pc-windows-gnu/release/valor-idle-hub.exe'),
            (Join-Path $PSScriptRoot 'target/release/valor-idle-hub.exe')
        )
        if ($env:LOCALAPPDATA) {
            $candidates += Join-Path $env:LOCALAPPDATA 'Programs/ValorIdleHub/valor-idle-hub.exe'
        }
    }
    $ExecutablePath = $candidates | Where-Object { Test-Path -LiteralPath $_ -PathType Leaf } | Select-Object -First 1
}
if (-not $ExecutablePath -or -not (Test-Path -LiteralPath $ExecutablePath -PathType Leaf)) {
    throw 'Executável não encontrado. Use -ExecutablePath com o caminho do valor-idle-hub.exe instalado ou extraído.'
}
$executable = (Resolve-Path -LiteralPath $ExecutablePath).Path
if ([IO.Path]::GetExtension($executable) -ne '.exe') { throw 'Informe o executável .exe do hub Windows.' }
if ($Economico) {
    Start-Process -FilePath $executable -ArgumentList '--economico' -WorkingDirectory (Split-Path -Parent $executable)
    Write-Output 'Hub local iniciado em modo econômico. Os perfis continuam no aplicativo Windows.'
} else {
    Start-Process -FilePath $executable -WorkingDirectory (Split-Path -Parent $executable)
    Write-Output 'Hub local iniciado. Os perfis locais continuam no aplicativo Windows.'
}
