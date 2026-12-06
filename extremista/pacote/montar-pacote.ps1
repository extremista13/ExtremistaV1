# Monta o extreme.zip (pasta pronta, ja compilada) que vai nas Releases do GitHub.
# Leva: os arquivos do repositorio (git ls-files), o victory.exe compilado + D3D12\D3D12Core.dll, este LEIA-ME.txt e
# os dois .exe de abrir (compilados aqui a partir de extremista\launcher\abrir.cs). Nunca leva arquivos do jogo,
# victory.toml, saves pessoais, logs ou caches (nada disso esta no git).
#   powershell -ExecutionPolicy Bypass -File extremista\pacote\montar-pacote.ps1 [-Exe <victory.exe>] [-Saida <pasta>]
param([string]$Exe = '', [string]$Saida = '')
$ErrorActionPreference = 'Stop'
$raiz = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
if (-not $Exe) { $Exe = Join-Path $raiz 'target\release\victory.exe' }
if (-not $Saida) { $Saida = Join-Path (Split-Path $raiz) 'pacote-extreme' }
$d3d = Join-Path (Split-Path $Exe) 'D3D12\D3D12Core.dll'
$csc = Join-Path $env:WINDIR 'Microsoft.NET\Framework64\v4.0.30319\csc.exe'
$git = (Get-Command git -ErrorAction SilentlyContinue).Source
if (-not $git) { $git = 'C:\Program Files\Git\cmd\git.exe' }
foreach ($p in $Exe, $d3d, $csc, $git) { if (-not (Test-Path $p)) { throw "Nao achei: $p" } }

$pasta = Join-Path $Saida 'extreme'
$zip = Join-Path $Saida 'extreme.zip'
if (Test-Path $pasta) { throw "Ja existe $pasta. Apague ou escolha outra -Saida." }
if (Test-Path $zip) { throw "Ja existe $zip. Apague ou escolha outra -Saida." }
New-Item -ItemType Directory -Force $pasta | Out-Null

# 1. arquivos do repositorio
$arquivos = & $git -C $raiz ls-files
if ($LASTEXITCODE -ne 0 -or -not $arquivos) { throw 'git ls-files falhou' }
foreach ($f in $arquivos) {
  $de = Join-Path $raiz $f; $para = Join-Path $pasta $f
  New-Item -ItemType Directory -Force (Split-Path $para) | Out-Null
  Copy-Item -LiteralPath $de -Destination $para
}

# 2. jogo compilado + Agility SDK (Windows 10)
New-Item -ItemType Directory -Force (Join-Path $pasta 'target\release\D3D12') | Out-Null
Copy-Item $Exe (Join-Path $pasta 'target\release\victory.exe')
Copy-Item $d3d (Join-Path $pasta 'target\release\D3D12\D3D12Core.dll')

# 3. LEIA-ME e os dois .exe de abrir
Copy-Item (Join-Path $PSScriptRoot 'LEIA-ME.txt') (Join-Path $pasta 'LEIA-ME.txt')
$cs = Join-Path $raiz 'extremista\launcher\abrir.cs'
$ico = Join-Path $raiz 'extremista\launcher\icone.ico'
& $csc /nologo /target:winexe "/win32icon:$ico" /r:System.Windows.Forms.dll "/out:$(Join-Path $pasta 'Jogar extreme.exe')" $cs
if ($LASTEXITCODE -ne 0) { throw 'csc falhou (Jogar)' }
& $csc /nologo /target:winexe "/win32icon:$ico" /r:System.Windows.Forms.dll /define:PREPARAR "/out:$(Join-Path $pasta 'Preparar shaders (1a vez).exe')" $cs
if ($LASTEXITCODE -ne 0) { throw 'csc falhou (Preparar)' }

# 4. zip (caminhos com /, abre em qualquer extrator)
# (o ZipFile.CreateFromDirectory do .NET Framework grava "\" nos caminhos; por isso as entradas sao feitas uma a uma)
Add-Type -AssemblyName System.IO.Compression, System.IO.Compression.FileSystem
$base = Split-Path $pasta -Leaf
$fs = [IO.File]::Open($zip, [IO.FileMode]::CreateNew)
$arc = New-Object IO.Compression.ZipArchive($fs, [IO.Compression.ZipArchiveMode]::Create)
try {
  foreach ($a in Get-ChildItem $pasta -Recurse -File) {
    $nome = $base + '/' + $a.FullName.Substring($pasta.Length + 1).Replace('\', '/')
    [void][IO.Compression.ZipFileExtensions]::CreateEntryFromFile($arc, $a.FullName, $nome, [IO.Compression.CompressionLevel]::Optimal)
  }
} finally { $arc.Dispose(); $fs.Dispose() }
$h = (Get-FileHash $zip -Algorithm SHA256).Hash.ToLower()
$mb = [math]::Round((Get-Item $zip).Length / 1MB, 1)
"pronto: $zip ($mb MB)"
"victory.exe: $((Get-FileHash $Exe).Hash.ToLower())"
"sha256 do zip: $h"
