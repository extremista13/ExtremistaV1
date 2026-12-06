# Roda junto com o jogo (chamado por jogar-extremista.ps1): a cada 30 s grava o uso da GPU (3D) do victory
# e a memoria dele na placa (dedicated) e na RAM (shared), pelos contadores do Windows. Sai quando o jogo fecha.
# Saida: <esta pasta>\monitor-gpu\gpu-AAAAMMDD-HHMMSS.csv
$dir = Join-Path $PSScriptRoot 'monitor-gpu'
New-Item -ItemType Directory -Force $dir | Out-Null
$t = 0; while (-not ($p = Get-Process victory -ErrorAction SilentlyContinue | Select -First 1) -and $t -lt 600) { Start-Sleep 5; $t += 5 }
if (-not $p) { return }
$csv = Join-Path $dir ("gpu-{0}.csv" -f (Get-Date -Format 'yyyyMMdd-HHmmss'))
'hora,util3d,dedicada_mb,shared_mb,placa_total_mb' | Out-File $csv -Encoding ascii
$id = $p.Id
while (-not $p.HasExited) {
  try {
    $c = Get-Counter -Counter @("\GPU Engine(pid_${id}_*engtype_3D)\Utilization Percentage", "\GPU Process Memory(pid_${id}_*)\Dedicated Usage", "\GPU Process Memory(pid_${id}_*)\Shared Usage", "\GPU Adapter Memory(*)\Dedicated Usage") -ErrorAction SilentlyContinue
    $s = $c.CounterSamples
    $u = ($s | ? { $_.Path -like '*utilization percentage' } | Measure CookedValue -Sum).Sum
    $d = ($s | ? { $_.Path -like '*gpu process memory*dedicated usage' } | Measure CookedValue -Sum).Sum / 1MB
    $sh = ($s | ? { $_.Path -like '*shared usage' } | Measure CookedValue -Sum).Sum / 1MB
    $a = ($s | ? { $_.Path -like '*gpu adapter memory*dedicated usage' } | Measure CookedValue -Maximum).Maximum / 1MB
    ("{0},{1:F0},{2:F0},{3:F0},{4:F0}" -f (Get-Date -Format 'HH:mm:ss'), $u, $d, $sh, $a) | Out-File $csv -Append -Encoding ascii
  } catch {}
  Start-Sleep 30
}
