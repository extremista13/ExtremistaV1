# Build: Extremista V1 - abre o jogo com a configuracao do ExtremistaV1 (Series S sempre).
# FSR 4 performance + Frame Generation, borderless, teto de 36,5 fps reais (73 na tela, dentro de 75 Hz FreeSync),
# 6 threads de gravacao, limpeza da VRAM parada. Faz backup dos saves antes de abrir.
# Uso: .\jogar-extremista.ps1                    (seus saves; FSR 4)
#      .\jogar-extremista.ps1 -Save casa-jason   (comeca na casa do Jason, numa pasta de dados separada)
#      .\jogar-extremista.ps1 -Fsr3              (FSR 3.1: ~+1 fps, imagem um pouco pior)
#      .\jogar-extremista.ps1 -Preparar          (so na 1a vez: traduz e aquece os shaders, sem jogar)
param([ValidateSet('inicio', 'casa-jason')][string]$Save = 'inicio', [switch]$Fsr3, [switch]$Preparar)
. "$PSScriptRoot\config.ps1"
$rv = Split-Path $PSScriptRoot -Parent
Get-ChildItem env: | ? { $_.Name -match '^(VICTORY|JAXE|MIMALLOC)_' } | % { Remove-Item "env:$($_.Name)" }
if (Get-Process victory -ErrorAction SilentlyContinue) { 'O jogo ja esta aberto.'; return }
if (-not (Test-Path "$rv\target\release\victory.exe")) { "Compile antes (na raiz): cargo build --locked --release -p victory"; return }
if (-not $JogoExe -or -not (Test-Path $JogoExe)) {
  'Escolha o game_scarlett_master.exe do seu dump (fica gravado no victory.toml)...'
  if (-not (Select-JogoExe) -or -not (Test-Path $JogoExe)) { 'Sem o jogo nao da para abrir.'; return }
}

function Copy-Saves([string]$de, [string]$nome) {
  if (-not (Test-Path $de) -or -not (Get-ChildItem $de -Recurse -File -ErrorAction SilentlyContinue)) { return }
  $bk = Join-Path $BackupSaves ("$nome-" + (Get-Date -Format 'yyyyMMdd-HHmmss'))
  New-Item -ItemType Directory -Force $bk | Out-Null
  Copy-Item "$de\*" $bk -Recurse
  "saves copiados para $bk"
}

if ($Save -eq 'casa-jason') {
  # Pasta de dados so deste modo: os seus saves (config.ps1) nao sao tocados. A cada partida volta
  # para o comeco da casa do Jason; o progresso anterior deste modo vai para o backup.
  $dados = Join-Path $DadosDir 'casa-jason\data'
  $sj = Join-Path $dados '7952987A\saves'
  Copy-Saves $sj 'casa-jason'
  if (Test-Path $sj) { Remove-Item $sj -Recurse -Force }
  New-Item -ItemType Directory -Force $sj | Out-Null
  Copy-Item "$PSScriptRoot\saves\casa-jason\*" $sj -Recurse
  $env:VICTORY_DATA_DIR = $dados
  "modo Casa Jason: dados em $dados"
} elseif (-not $Preparar) {
  Copy-Saves $Saves 'principal'
}

Set-Location $rv
$more = @{
  VICTORY_LOD_SCALE = '0.5'; VICTORY_INPLACE = '2'; VICTORY_CARD_WINDOWS_MB = '2048'; VICTORY_TITLE_TEX_POOL_MB = '3072'
  VICTORY_ASK_SLEEP = '1'; VICTORY_THIN_SPLIT = '1'; VICTORY_HIDE_CURSOR = '1'; VICTORY_TEXTURE_MIP_DROP = '1'
  VICTORY_VRAM_TARGET_PERCENT = '80'; VICTORY_TEXTURE_ROOM_PERCENT = '88'; VICTORY_FRAME_INTERVAL_MS = '27.4'
  VICTORY_CARD_WINDOWS_IDLE = '1'; VICTORY_BENCH_COORDS = '1'; VICTORY_THIN_THREADS = '6'
}
# (VICTORY_BENCH_COORDS=1: a posicao do jogador no log a cada 5 s)
if ($Fsr3) { $more.VICTORY_FSR_VERSION = '3' }
$base = @{ Exe = $JogoExe; Console = 'series-s'; Build = 'release'; More = $more }
if ($Preparar) {
  # 1a vez (ou depois de atualizar): traduz os shaders e aquece todos os pipelines (pode levar de 10 min a 1 h)
  & "$rv\scripts\play.ps1" @base -Shaders
  & "$rv\scripts\play.ps1" @base -WarmAll
  return
}
Start-Process powershell -WindowStyle Hidden -ArgumentList "-NoProfile -ExecutionPolicy Bypass -File `"$PSScriptRoot\monitor-gpu.ps1`""
& "$rv\scripts\play.ps1" @base -Borderless -Fsr4K performance -FrameGen -Log
