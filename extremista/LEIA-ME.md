# Pasta `extremista\`

O que é próprio do extreme, separado do motor (ReVIctory/VIctory). Todos os scripts são para o PowerShell e
rodam a partir da raiz do projeto.

| Arquivo | Para que serve |
|---|---|
| `config.ps1` | Caminhos de quem usa: o jogo vem do `victory.toml` (raiz do projeto) e os dados/saves de `%LOCALAPPDATA%\revictory` (ou do `data_dir` do `victory.toml`). Na 1ª vez pede o `game_scarlett_master.exe`. |
| `escolher-jogo.ps1` | Escolhe ou troca o `game_scarlett_master.exe` e grava no `victory.toml`. |
| `jogar-extremista.ps1` | Abre o jogo com a configuração do extreme (Series S, FSR 4 + Frame Generation, limite de 27,4 ms, 6 threads de gravação). Faz backup dos saves antes. Opções: `-Save casa-jason`, `-Fsr3`, `-Preparar` (traduz os shaders e aquece os pipelines na 1ª vez). |
| `monitor-gpu.ps1` | Roda junto com o jogo e grava a cada 30 s o uso da GPU (3D) e a memória na placa e na RAM compartilhada, em `extremista\monitor-gpu\`. |
| `criar-atalho.ps1` / `criar-atalho.cmd` | Cria o atalho "GTA 6 - extreme" na área de trabalho. |
| `launcher\launcher.ps1` | O launcher (janela WPF): "Começar em" Início ou Save Casa Jason, backup dos saves, pastas de saves e logs. |
| `launcher\abrir-launcher.vbs` | Abre o launcher sem mostrar a janela do PowerShell (é o que o atalho usa). |
| `launcher\abrir.cs` | Código dos dois `.exe` do pacote pronto (`Jogar extreme.exe` e `Preparar shaders (1a vez).exe`). |
| `pacote\montar-pacote.ps1` | Monta o `extreme.zip` das Releases: arquivos do repositório + `victory.exe` compilado + `D3D12Core.dll` + os dois `.exe`. |
| `pacote\LEIA-ME.txt` | O LEIA-ME que vai na raiz do zip. |
| `launcher\fazer-icone.ps1` | Gera `icone.ico`/`icone.png` a partir do texto "GTA 6". |
| `saves\casa-jason\` | Save de partida do capítulo 1 (casa do Jason). |

Para mudar a configuração do jogo (limite de fps, VRAM, threads), edite as variáveis `VICTORY_*` no começo de
`jogar-extremista.ps1`; a explicação de cada uma está no [README](../README.md).
