$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$temp = Join-Path ([IO.Path]::GetTempPath()) ('valor-idle-launchers-' + [guid]::NewGuid().ToString('N'))
$null = New-Item -ItemType Directory -Path $temp
$state = [pscustomobject]@{ Launches = [Collections.Generic.List[object]]::new(); Killed = $false }
function Assert-True($Condition, $Message) { if (-not $Condition) { throw $Message } }
function Start-Process {
    param($FilePath, $ArgumentList, $WindowStyle, [switch]$PassThru, $WorkingDirectory)
    $state.Launches.Add(@{ FilePath = $FilePath; Arguments = $ArgumentList; WindowStyle = $WindowStyle })
    if ($PassThru) {
        $fake = [pscustomobject]@{ HasExited = $false }
        $fake | Add-Member ScriptMethod Kill { $state.Killed = $true; $this.HasExited = $true }
        $fake | Add-Member ScriptMethod WaitForExit { }
        return $fake
    }
}
function Invoke-WebRequest {
    param([switch]$UseBasicParsing, $Uri, $TimeoutSec)
    return [pscustomobject]@{ StatusCode = 200; Content = "ok`n" }
}
function Read-Host { param($Prompt) return '' }
$saved = @{}
foreach ($name in @('VPS_HOST', 'VPS_USER', 'VPS_PORT', 'VPS_KEY_PATH')) {
    $saved[$name] = [Environment]::GetEnvironmentVariable($name, 'Process')
}
try {
    $executable = Join-Path $temp 'valor-idle-hub.exe'
    $key = Join-Path $temp 'test key'
    [IO.File]::WriteAllText($executable, 'mock: never executed')
    [IO.File]::WriteAllText($key, 'mock: never used by SSH')
    & (Join-Path $root 'iniciar-local.ps1') -ExecutablePath $executable | Out-Null
    Assert-True ($state.Launches.Count -eq 1) 'Local launcher did not start the specified executable'
    Assert-True ($state.Launches[0].FilePath -eq $executable) 'Wrong executable'
    Assert-True (-not $state.Launches[0].Arguments) 'Normal launcher enabled an option implicitly'
    & (Join-Path $root 'iniciar-local.ps1') -ExecutablePath $executable -Economico | Out-Null
    Assert-True ($state.Launches[1].Arguments -eq '--economico') 'Economy option was not forwarded'
    $state.Launches.RemoveAt(1)
    $env:VPS_HOST = 'example.invalid'
    $env:VPS_USER = 'test-user'
    $env:VPS_PORT = '2222'
    $env:VPS_KEY_PATH = $key
    $probe = [Net.Sockets.TcpListener]::new([Net.IPAddress]::Loopback, 0)
    $probe.Start()
    $port = $probe.LocalEndpoint.Port
    $probe.Stop()
    & (Join-Path $root 'iniciar-vps.ps1') -LocalPort $port -RemotePort 8791 -NoBrowser | Out-Null
    Assert-True ($state.Launches.Count -eq 2) 'Remote launcher started an unexpected process'
    $remote = $state.Launches[1]
    Assert-True ($remote.WindowStyle -eq 'Hidden') 'SSH helper is not hidden'
    Assert-True ($remote.Arguments -contains "127.0.0.1:${port}:127.0.0.1:8791") 'Tunnel bind differs'
    Assert-True ($remote.Arguments -contains 'BatchMode=yes') 'SSH is interactive'
    Assert-True ($remote.Arguments -contains ('"' + $key + '"')) 'Key path with spaces is not quoted'
    Assert-True $state.Killed 'Owned tunnel was not closed'
    $probe.Start()
    $occupiedPort = $probe.LocalEndpoint.Port
    try {
        $rejected = $false
        try { & (Join-Path $root 'iniciar-vps.ps1') -LocalPort $occupiedPort -NoBrowser | Out-Null }
        catch { $rejected = $true }
        Assert-True $rejected 'Occupied local port was accepted'
        Assert-True ($state.Launches.Count -eq 2) 'A process started despite the occupied port'
    } finally { $probe.Stop() }
    $env:VPS_HOST = '-oInvalidOption'
    $rejected = $false
    try { & (Join-Path $root 'iniciar-vps.ps1') -NoBrowser | Out-Null } catch { $rejected = $true }
    Assert-True $rejected 'Invalid host accepted'
    Write-Output 'PASS: launchers separados, túnel loopback, chave com espaços, cleanup e porta ocupada (processos simulados).'
} finally {
    foreach ($name in $saved.Keys) { [Environment]::SetEnvironmentVariable($name, $saved[$name], 'Process') }
    # Exact, newly created files only; no recursive filesystem operation.
    Remove-Item -LiteralPath $executable, $key -ErrorAction SilentlyContinue
    Remove-Item -LiteralPath $temp -ErrorAction SilentlyContinue
}
