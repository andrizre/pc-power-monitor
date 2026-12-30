param([string]$ConfigSource, [string]$ResultFile)
$ErrorActionPreference = 'Stop'

# Work runs elevated. Kept in a here-string so the elevated process gets it via
# -EncodedCommand (in-memory at launch), never re-read from user-writable temp.
$work = @'
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$dir = 'C:\Tools\LibreHardwareMonitor'
$exe = Join-Path $dir 'LibreHardwareMonitor.exe'
$lib = Join-Path $dir 'LibreHardwareMonitorLib.dll'
$cfg = Join-Path $dir 'LibreHardwareMonitor.config'
$url = 'https://github.com/LibreHardwareMonitor/LibreHardwareMonitor/releases/download/v0.9.6/LibreHardwareMonitor.zip'

function Fail([string]$msg) {
  Set-Content -Path $ResultFile -Value ("ERR:" + $msg) -Encoding UTF8
  exit 1
}
function LhmReady {
  try {
    $r = Invoke-WebRequest -Uri 'http://127.0.0.1:8085/data.json' -UseBasicParsing -TimeoutSec 2
    return (($r.StatusCode -eq 200) -and ($r.Content -match '"CPU Package"'))
  } catch { return $false }
}
function RegisterTask {
  & schtasks.exe /Create /TN LibreHardwareMonitor /TR ('"' + $exe + '"') /SC ONLOGON /RL HIGHEST /F | Out-Null
  if ($LASTEXITCODE -ne 0) { Fail 'Gagal mendaftarkan autostart LHM.' }
}

try {
  if (-not ((Test-Path $exe) -and (Test-Path $lib))) {
    [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
    $zip = Join-Path $env:TEMP 'LibreHardwareMonitor.zip'
    try { Invoke-WebRequest -Uri $url -OutFile $zip -UseBasicParsing -TimeoutSec 60 } catch { Fail 'Download LHM gagal. Cek koneksi internet.' }
    try { New-Item -ItemType Directory -Force -Path $dir | Out-Null } catch { Fail 'Tidak bisa membuat folder C:\Tools\LibreHardwareMonitor.' }
    try { Expand-Archive -Path $zip -DestinationPath $dir -Force } catch { Remove-Item -Path $dir -Recurse -Force -ErrorAction SilentlyContinue; Fail 'Extract LHM gagal.' }
    if (-not ((Test-Path $exe) -and (Test-Path $lib))) { Remove-Item -Path $dir -Recurse -Force -ErrorAction SilentlyContinue; Fail 'File LHM tidak lengkap setelah extract.' }
    Remove-Item -Path $zip -Force -ErrorAction SilentlyContinue
  }

  if (LhmReady) {
    RegisterTask
  } else {
    Get-Process -Name 'LibreHardwareMonitor' -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
    Start-Sleep -Milliseconds 800
    try { Copy-Item -Path $ConfigSource -Destination $cfg -Force } catch { Fail 'Gagal menulis config LHM.' }
    RegisterTask
    Start-Process -FilePath $exe -WorkingDirectory $dir
    $ok = $false
    for ($i = 0; $i -lt 30; $i++) {
      Start-Sleep -Milliseconds 500
      if (LhmReady) { $ok = $true; break }
    }
    if (-not $ok) { Fail 'LHM jalan tapi CPU Package belum terbaca di web server 8085.' }
  }

  Set-Content -Path $ResultFile -Value 'OK' -Encoding UTF8
  exit 0
} catch {
  Fail ('Gagal: ' + $_.Exception.Message)
}
'@

if (-not ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
  try {
    $prelude = "`$ConfigSource = '" + ($ConfigSource -replace "'", "''") + "'; `$ResultFile = '" + ($ResultFile -replace "'", "''") + "'`r`n"
    $enc = [Convert]::ToBase64String([Text.Encoding]::Unicode.GetBytes($prelude + $work))
    # No -Wait: elevated process starts LHM, so waiting would block until LHM exits.
    # Rust polls $ResultFile written by the elevated process.
    Start-Process -FilePath 'powershell.exe' -Verb RunAs -ArgumentList ('-NoProfile -ExecutionPolicy Bypass -EncodedCommand ' + $enc) -WindowStyle Hidden
    exit 0
  } catch {
    Set-Content -Path $ResultFile -Value 'ERR:Izin admin dibatalkan.' -Encoding UTF8
    exit 1
  }
}

& ([ScriptBlock]::Create($work))
