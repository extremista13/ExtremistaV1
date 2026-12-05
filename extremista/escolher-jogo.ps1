# Escolhe (ou troca) o game_scarlett_master.exe usado pelo ExtremistaV1 e grava no victory.toml.
# Uso: powershell -ExecutionPolicy Bypass -File extremista\escolher-jogo.ps1
. "$PSScriptRoot\config.ps1"
if (Select-JogoExe) { "Jogo: $JogoExe (gravado em $Toml)" } else { 'Nada escolhido.' }
