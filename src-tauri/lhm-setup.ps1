param([string]$ConfigSource, [string]$ResultFile)
$ErrorActionPreference = 'Stop'

if (-not ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
  try {
    $argLine = '-NoProfile -ExecutionPolicy Bypass -File "' + $PSCommandPath + '" -ConfigSource "' + $ConfigSource + '" -ResultFile "' + $ResultFile + '"'
    $p = Start-Process -FilePath 'powershell.exe' -Verb RunAs -ArgumentList $argLine -WindowStyle Hidden -Wait -PassThru
    exit $p.ExitCode
  } catch {
    Set-Content -Path $ResultFile -Value 'ERR:Izin admin dibatalkan.' -Encoding UTF8
    exit 1
  }
}

$dir = 'C:\Tools\LibreHardwareMonitor'
$exe = Join-Path $dir 'LibreHardwareMonitor.exe'
$cfg = Join-Path $dir 'LibreHardwareMonitor.config'
$url = 'https://github.com/LibreHardwareMonitor/LibreHardwareMonitor/releases/download/v0.9.6/LibreHardwareMonitor.zip'

function Fail([string]$msg) {
  Set-Content -Path $ResultFile -Value ("ERR:" + $msg) -Encoding UTF8
  exit 1
}
function WebUp {
  try {
    $r = Invoke-WebRequest -Uri 'http://127.0.0.1:8085/data.json' -UseBasicParsing -TimeoutSec 2
    return ($r.StatusCode -eq 200)
  } catch { return $false }
}

try {
  if (-not (Test-Path $exe)) {
    $zip = Join-Path $env:TEMP 'LibreHardwareMonitor.zip'
    try { Invoke-WebRequest -Uri $url -OutFile $zip -UseBasicParsing } catch { Fail 'Download LHM gagal. Cek koneksi internet.' }
    try { New-Item -ItemType Directory -Force -Path $dir | Out-Null } catch { Fail 'Tidak bisa membuat folder C:\Tools\LibreHardwareMonitor.' }
    try { Expand-Archive -Path $zip -DestinationPath $dir -Force } catch { Fail 'Extract LHM gagal.' }
    if (-not (Test-Path $exe)) { Fail 'File LHM tidak ditemukan setelah extract.' }
  }

  try { Copy-Item -Path $ConfigSource -Destination $cfg -Force } catch { Fail 'Gagal menulis config LHM.' }

  if (-not (WebUp)) {
    Get-Process -Name 'LibreHardwareMonitor' -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
    Start-Sleep -Milliseconds 500
    & schtasks.exe /Create /TN LibreHardwareMonitor /TR $exe /SC ONLOGON /RL HIGHEST /F | Out-Null
    if ($LASTEXITCODE -ne 0) { Fail 'Gagal mendaftarkan autostart LHM.' }
    Start-Process -FilePath $exe -WorkingDirectory $dir
    $ok = $false
    for ($i = 0; $i -lt 20; $i++) {
      Start-Sleep -Milliseconds 500
      if (WebUp) { $ok = $true; break }
    }
    if (-not $ok) { Fail 'LHM jalan tapi web server 8085 tidak merespons.' }
  }

  Set-Content -Path $ResultFile -Value 'OK' -Encoding UTF8
  exit 0
} catch {
  Fail ('Gagal: ' + $_.Exception.Message)
}
