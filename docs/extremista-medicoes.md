# Medições do extreme (i5-12400F + RX 7600 8 GB)

Como medimos e o que deu cada teste. PC: Intel Core i5-12400F (6 núcleos / 12 threads), AMD Radeon RX 7600 8 GB,
32 GB de RAM, Windows 10, monitor 75 Hz. Sempre no perfil **Series S**.

## Método

- **Cena fixa:** um save parado na cidade pesada (~6,8 mil draws por quadro). Parado, o ruído entre rodadas fica
  em ±0,2–0,5 fps; voando ou andando, a contagem de draws muda demais para comparar configurações.
- **Rodadas intercaladas:** base, variante, base, variante... (no mínimo 3–4 de cada), porque o mesmo build varia
  de uma rodada para outra.
- **Sempre olhar os draws:** parado, o mesmo save às vezes nasce com 7,0–7,2 mil draws e às vezes com 8,2–8,8 mil;
  comparar fps sem ajustar pelos draws engana.
- **Ferramentas:** o log do bench do VIctory (`BENCH_SPOT_END`, `avg_fps`), o PresentMon (frame time, 1% low) e
  os contadores de memória da GPU do Windows.

## Resultados

| Teste | Resultado |
|---|---|
| Cidade pesada, parado, FSR + Frame Generation | **~28 fps reais** (~56 na tela) |
| Voando pela cidade (~3 mil draws) | 35–37 fps reais |
| FSR Quality sem Frame Generation (120 s) | 26,0 fps de média, 1% low 11,4, VRAM ~5,5 GB |
| Uso de CPU na cena pesada | ~10,1 dos 12 núcleos lógicos (66 threads do jogo + 6 de gravação) |

**O gargalo é a CPU.** Por isso não ganhamos nada mudando o número de threads ou as opções de compilação.

## Sessões longas

Tiradas do log do jogo (uma linha de fps a cada ~5 s). "No mundo" conta as amostras com mais de mil draws por
quadro (fora de menus e telas de carregamento). Os fps são reais, sem os quadros do Frame Generation.

| Data | Versão | Jogo aberto | No mundo | Com a janela em foco | fps reais no mundo |
|---|---|---|---|---|---|
| 04/12 16:57 | anterior | 31 min | 29 min | 2 min | 25,8 |
| 04/12 18:05 | anterior | **3h34** | 2h38 | 2h14 | 24,2 |
| 04/12 21:48 | anterior | 1h43 | 1h17 | 52 min | 24,2 |
| 05/12 12:12 | **V1** | 2h29 | 1h23 | 1h22 | **27,9** |
| **Total** | | **8h17** | **5h47** | **4h30** | |

"Anterior" é a versão do extreme antes das correções do ReVictory-RDNA3 (mesma base ReVIctory 0.5.0 e mesma
configuração). Nenhuma das quatro terminou em erro do jogo: o log não tem falha de acesso nem perda da placa, e o
Visualizador de Eventos do Windows não registrou reset do driver de vídeo (evento 4101) nem falha do `victory.exe`
nesse período. A sessão das 16:57 terminou normal (código 0); nas outras três o processo foi encerrado de fora (código
0xFFFFFFFF, sem nenhuma linha de erro antes).

## Testado sem ganho

| Tentativa | Resultado |
|---|---|
| `-C target-cpu=native` | 27,80 fps contra 28,12 da base (4 rodadas intercaladas) |
| `target-cpu=native` + LTO "fat" | 27,69 fps |
| `VICTORY_SUBMIT_FRAMES=2`, `VICTORY_SUBMIT_DEPTH=128` | igual à base |
| Chaves RAGE9 de qualidade (PR #113: cascatas de sombra, distância do mundo, árvores) | não mudam os draws parado; ficam desligadas |
| PRs #143, #128, #116, #142 do ReVIctory | ≈ −0,7 fps (#128 só corrige o céu piscando preto com `VICTORY_INPLACE=2`) |
| `VICTORY_LEVELS_ON_DEMAND` | estoura a VRAM de 8 GB |
| ReVIctory v0.6.0 (05/12) | 23,9–24,9 fps; a preparação dos quadros na CPU sobe para 21–23 ms |
| ReVIctory `main` de 06/12 (985d218, mais funções recompiladas) | 25,5 fps contra 27,5 do extreme (3 rodadas intercaladas), mesmo com ~900 draws a menos; preparação na CPU 22–25 ms contra 12–15 ms, quedas para 9–11 fps e ~0,5 GB a mais de VRAM |

## Comparação com a larp 1.1.6-amd (mesmo PC, 05–06/12/2026)

| | extreme | larp 1.1.6-amd |
|---|---|---|
| Mesma cena parada (~6,9 mil draws) | ~28 fps reais | ~32 fps reais (com `lod_scale = 0.5`) |
| VRAM | ~5,5 GB, sem transbordar | ~7,2 GB + 1–1,8 GB na RAM compartilhada |
| Ritmo dos quadros | limite de 27,4 ms | só aceita limite de 30, 40, 60, 120 ou 240 |

Na larp, o painel F9 aberto dá engasgos de ~60 ms (1% low de 35–39 caiu para 16–17 fps), e as opções gráficas do
F10 (ray tracing, texturas) não mudaram o fps parado.
