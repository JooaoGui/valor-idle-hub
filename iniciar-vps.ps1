[CmdletBinding()]
param(
    [ValidateRange(1024, 65535)][int]$LocalPort = 8787,
    [ValidateRange(1, 65535)][int]$RemotePort = 8787,
    [switch]$NoBrowser
)

$ErrorActionPreference = 'Stop'
function Get-VpsSetting([string]$Name, [string]$Default = '') {
    foreach ($scope in @('Process', 'User', 'Machine')) {
        $value = [Environment]::GetEnvironmentVariable($Name, $scope)
        if (-not [string]::IsNullOrWhiteSpace($value)) { return $value }
    }
    return $Default
}
$vpsHost = Get-VpsSetting 'VPS_HOST'
$vpsUser = Get-VpsSetting 'VPS_USER'
$vpsPort = Get-VpsSetting 'VPS_PORT' '22'
$vpsKeyPath = Get-VpsSetting 'VPS_KEY_PATH'
if ($vpsHost -notmatch '^[a-zA-Z0-9][a-zA-Z0-9.:-]*$' -or $vpsUser -notmatch '^[a-zA-Z0-9_][a-zA-Z0-9_.-]*$') {
    throw 'Configure VPS_HOST e VPS_USER nas variáveis de ambiente do usuário Windows.'
}
if ($vpsPort -notmatch '^\d{1,5}$' -or [int]$vpsPort -lt 1 -or [int]$vpsPort -gt 65535) {
    throw 'VPS_PORT deve ser uma porta SSH válida.'
}
$ssh = (Get-Command ssh.exe -ErrorAction Stop).Source
$arguments = @('-N', '-T', '-o', 'BatchMode=yes', '-o', 'ExitOnForwardFailure=yes',
    '-o', 'ServerAliveInterval=30', '-o', 'ServerAliveCountMax=3', '-p', $vpsPort,
    '-L', "127.0.0.1:${LocalPort}:127.0.0.1:${RemotePort}")
if ($vpsKeyPath) {
    $vpsKeyPath = [Environment]::ExpandEnvironmentVariables($vpsKeyPath)
    if ($vpsKeyPath.StartsWith('~/') -or $vpsKeyPath.StartsWith('~\')) {
        $vpsKeyPath = Join-Path ([Environment]::GetFolderPath('UserProfile')) $vpsKeyPath.Substring(2)
    }
    if (-not (Test-Path -LiteralPath $vpsKeyPath -PathType Leaf) -or $vpsKeyPath.Contains('"')) {
        throw 'VPS_KEY_PATH não aponta para uma chave SSH existente.'
    }
    $key = (Resolve-Path -LiteralPath $vpsKeyPath).Path
    # Start-Process joins ArgumentList on Windows; quote the one path argument.
    $arguments += @('-i', ('"' + $key + '"'))
}
$arguments += "${vpsUser}@${vpsHost}"

# Refuse to reuse a port that may belong to another service or tunnel.
$probe = [Net.Sockets.TcpListener]::new([Net.IPAddress]::Loopback, $LocalPort)
try { $probe.Start() } catch { throw 'Porta local ocupada. Escolha outra com -LocalPort.' } finally { $probe.Stop() }
$tunnel = $null
try {
    $tunnel = Start-Process -FilePath $ssh -ArgumentList $arguments -WindowStyle Hidden -PassThru
    $ready = $false
    for ($attempt = 0; $attempt -lt 30; $attempt++) {
        if ($tunnel.HasExited) { break }
        try {
            $response = Invoke-WebRequest -UseBasicParsing -Uri "http://127.0.0.1:$LocalPort/healthz" -TimeoutSec 1
            if ($response.StatusCode -eq 200 -and $response.Content.Trim() -eq 'ok') { $ready = $true; break }
        } catch { }
        Start-Sleep -Milliseconds 300
    }
    if (-not $ready -or $tunnel.HasExited) {
        throw 'Túnel indisponível. Confira SSH por chave/agente, chave do servidor conhecida e hub ativo na porta remota. Nenhum serviço da VPS foi alterado.'
    }
    $url = "http://127.0.0.1:$LocalPort/"
    if (-not $NoBrowser) { Start-Process $url }
    Write-Output "Interface VPS: $url"
    Write-Output 'Os navegadores e perfis ficam na VPS. Fechar o túnel não para os containers.'
    $null = Read-Host 'Pressione Enter para fechar apenas este túnel'
} finally {
    if ($tunnel -and -not $tunnel.HasExited) { $tunnel.Kill(); $tunnel.WaitForExit() }
}
