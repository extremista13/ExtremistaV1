# ExtremistaV1: caminhos de quem usa. Nada aqui e fixo: o jogo vem do victory.toml (raiz do projeto) e os
# dados/saves do padrao do ReVIctory (%LOCALAPPDATA%\revictory) ou do data_dir do victory.toml.
# Na 1a vez o launcher (ou o jogar-extremista.ps1) pede o game_scarlett_master.exe e grava no victory.toml.
# Para trocar o jogo depois: extremista\escolher-jogo.ps1
$RaizProjeto = Split-Path $PSScriptRoot -Parent
$Toml = Join-Path $RaizProjeto 'victory.toml'

function Get-TomlPath([string]$chave) {
  if (-not (Test-Path $Toml)) { return $null }
  $m = Select-String -Path $Toml -Pattern "^\s*$chave\s*=\s*['""]([^'""]+)['""]" | Select-Object -First 1
  if ($m) { $m.Matches[0].Groups[1].Value }
}

function Update-Caminhos {
  $jogoDir = Get-TomlPath 'game_dir'
  $script:JogoExe = if ($jogoDir) { [IO.Path]::Combine($jogoDir, 'game_scarlett_master.exe') } else { $null }
  $dataDir = Get-TomlPath 'data_dir'
  if (-not $dataDir) { $dataDir = [IO.Path]::Combine($env:LOCALAPPDATA, 'revictory\data') }
  $script:DadosDir    = [IO.Path]::GetDirectoryName($dataDir.TrimEnd('\'))                  # o modo Casa Jason usa <DadosDir>\casa-jason
  $script:Saves       = [IO.Path]::Combine($dataDir, '7952987A\saves')          # saves do jogo
  $script:BackupSaves = [IO.Path]::Combine($script:DadosDir, 'backup-saves')    # backups automaticos antes de cada partida
}

# Grava a pasta do jogo no victory.toml (cria a partir do victory.example.toml se nao existir).
function Set-JogoDir([string]$dir) {
  if (-not (Test-Path $Toml)) { Copy-Item (Join-Path $RaizProjeto 'victory.example.toml') $Toml }
  $t = [IO.File]::ReadAllText($Toml)
  $linha = "game_dir = '$dir'"
  if ($t -match '(?m)^\s*game_dir\s*=') { $t = [regex]::Replace($t, '(?m)^\s*game_dir\s*=.*$', { param($m) $linha }) }
  else { $t = [regex]::Replace($t, '(?m)^\[paths\]\s*$', { param($m) "[paths]`r`n$linha" }) }
  [IO.File]::WriteAllText($Toml, $t, (New-Object Text.UTF8Encoding $false))
  Update-Caminhos
}

# Janela para escolher o game_scarlett_master.exe; devolve $true se escolheu.
function Select-JogoExe {
  Add-Type -AssemblyName PresentationFramework
  $d = New-Object Microsoft.Win32.OpenFileDialog
  $d.Title = 'Escolha o game_scarlett_master.exe do seu dump'
  $d.Filter = 'game_scarlett_master.exe|game_scarlett_master.exe|Executaveis (*.exe)|*.exe'
  if (-not $d.ShowDialog()) { return $false }
  Set-JogoDir (Split-Path $d.FileName -Parent)
  $true
}

Update-Caminhos
