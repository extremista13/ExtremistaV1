# Cria o atalho "GTA 6 - Extremista V1" na area de trabalho (abre o launcher, com o icone do projeto).
# Uso: clique duas vezes em criar-atalho.cmd, ou: powershell -ExecutionPolicy Bypass -File extremista\criar-atalho.ps1
param([string]$Pasta = [Environment]::GetFolderPath('Desktop'))
$vbs = Join-Path $PSScriptRoot 'launcher\abrir-launcher.vbs'
$ico = Join-Path $PSScriptRoot 'launcher\icone.ico'
$lnk = Join-Path $Pasta 'GTA 6 - Extremista V1.lnk'
$a = (New-Object -ComObject WScript.Shell).CreateShortcut($lnk)
$a.TargetPath = Join-Path $env:WINDIR 'System32\wscript.exe'
$a.Arguments = "`"$vbs`""
$a.WorkingDirectory = Split-Path $vbs
$a.IconLocation = "$ico,0"
$a.Description = 'Build: Extremista V1'
$a.Save()
"Atalho criado: $lnk"
