# Histórico de versões

## V1 (dezembro de 2026)

Primeira versão pública, sobre o **ReVIctory 0.5.0**.

### Código
- Agility SDK 1.620 (`SDK_VERSION` 621 → 620), necessário no Windows 10.
- Esconder o cursor do mouse no jogo (`VICTORY_HIDE_CURSOR=1`).
- Ritmo do Frame Generation ajustado (`victory-gpu\src\framegen.rs`).
- Gravação dividida entre threads (PR #51 + PR #41, `VICTORY_THIN_SPLIT=1`).
- Orçamentos de páginas pelo tamanho da placa: 8 GB usa 1 GiB de páginas de ray tracing (PR #77).
- Baixar níveis de mip das texturas (PR #69, `VICTORY_TEXTURE_MIP_DROP=1`).
- Liberar janelas de memória da placa quando paradas (`VICTORY_CARD_WINDOWS_IDLE=1`).
- Patch SSE4a do console e "quiet watch" (Port Gellhorn).
- Correções do ReVictory-RDNA3: BAR share (#48), decodificação BC7 rápida (#55), guardas ef81a86, extras do
  recompilador (676f08c, b7eb289).
- Chaves RAGE9 de qualidade (PR #113), desligadas por padrão.
- Gancho de PGO no bench (só com `--cfg victory_pgo`).

### Configuração e launcher
- Perfil Series S fixo, FSR 4 + Frame Generation, limite de 27,4 ms (36,5 fps reais / 73 na tela, FreeSync 75 Hz).
- Perfil de VRAM para placas de 8 GB (`VICTORY_VRAM_TARGET_PERCENT=80`, `VICTORY_TEXTURE_ROOM_PERCENT=88`).
- Launcher para Windows: "Começar em" Início ou Save Casa Jason (pasta de dados separada), backup dos saves antes de
  cada partida, atalho "GTA 6 - extreme", escolha do `game_scarlett_master.exe` por janela.

### Documentação
- Guia passo a passo do zero até jogar, tabela de status, resumo técnico, testes, resumo em inglês.
- Medições e comparação com outras builds em `docs/extremista-medicoes.md`.
- Sessões longas (3h34 seguidas, 5h47 no mundo somando 4 sessões) e as quatro barras do PortWatch no README.

### Nome e pacote pronto
- O projeto passa a se chamar **extreme** (repositório `extremista13/extreme`; os endereços antigos redirecionam).
- Pacote pronto `extreme.zip` nas Releases, montado por `extremista\pacote\montar-pacote.ps1`.
