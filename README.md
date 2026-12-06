# extreme

Versão pessoal ajustada para rodar o dump de **Xbox Series (perfil Series S)** do GTA 6 no PC.

> ### 🎯 Foco: placas de vídeo **AMD Radeon com 8 GB** + processadores **Intel**
> Todas as escolhas (limites de VRAM, FSR 4 + Frame Generation da AMD, threads, teto de fps) foram
> medidas e ajustadas para **AMD de 8 GB com CPU Intel**. Em NVIDIA ou placas com mais memória pode
> funcionar, mas não é o alvo e não foi testado.
>
> PC de teste: **Intel Core i5-12400F (6 núcleos / 12 threads) + AMD Radeon RX 7600 8 GB**, 32 GB de RAM,
> Windows 10, monitor 75 Hz.

> ### 💻 Leve para PC médio
> O extreme foi ajustado para **PC intermediário** (placa de 8 GB, processador de 6 núcleos): ele **cabe na
> memória da placa**, em vez de transbordar para a RAM. No mesmo PC de teste, perfil Series S, comparado com a
> larp 1.1.6-amd:
>
> | | **extreme** | larp 1.1.6-amd |
> |---|---|---|
> | Memória de vídeo | **~5,5 GB**, com teto de 80% da placa, sem transbordar | ~7,2 GB + ~1,7 GB transbordando para a RAM (7,7 de 8 GB da placa ocupados) |
> | Limite de fps | **36,5 reais / 73 na tela**, sob medida para 75 Hz | só 30, 40, 60, 120 ou 240 |
> | fps reais na cidade pesada, parado | ~28 | ~32 (com `lod_scale = 0.5`) |
>
> A larp tira uns fps a mais parada, mas **pesa mais**: ocupa quase toda a memória da placa e joga o resto na RAM.
> Método e números completos em [docs/extremista-medicoes.md](docs/extremista-medicoes.md).

> **Não contém nenhum arquivo do jogo.** Você precisa do seu próprio dump (`game_scarlett_master.exe`
> e os dados dele). Vem junto só um save de partida, o **Casa Jason** (capítulo 1), para começar direto.

![Launcher](extremista/launcher/previa.png)

## ⬇️ Download (instalação fácil, já compilado)

Baixe o **`extreme.zip`** em [**Releases**](https://github.com/extremista13/extreme/releases/latest), extraia
numa pasta sua (ex.: `C:\extreme`) e:
1. só na 1ª vez, clique duas vezes em **`Preparar shaders (1a vez).exe`** (pede o `game_scarlett_master.exe` do seu
   dump e prepara os shaders);
2. para jogar, clique duas vezes em **`Jogar extreme.exe`**.

Sem instalar Rust nem compilar nada. O `LEIA-ME.txt` dentro do zip explica cada passo. Quer compilar você mesmo?
Siga o [Guia passo a passo](#guia-passo-a-passo-do-zero-até-jogar).

## Status (RX 7600 8 GB, perfil Series S)

| Etapa | Status | Observação |
|---|---|---|
| Carrega o executável (PE32+, imports, TLS, relocações) | ✅ | o código x86-64 original roda nativo |
| Logos, introdução e menus | ✅ | |
| Modo história / mundo aberto | ✅ | save Casa Jason incluído (capítulo 1) |
| Andar, dirigir, missões | ✅ | 4 sessões longas em 04–05/12 |
| Desempenho | 🟡 | ~28 fps reais na cidade pesada (~56 na tela com FG), 35–37 voando |
| Sessões longas | ✅ | 3h34 seguidas sem fechar sozinho; 5h47 no mundo somando 4 sessões (com 8 GB a VRAM fica perto do limite) |
| Perfil Series X | ❌ | não é o alvo, não testado |
| Saída 1440p/4K no perfil Series S | ❌ | o próprio jogo recusa |
| NVIDIA ou placas com mais VRAM | ❌ | não testado |

### Nas quatro barras do PortWatch (história, gráficos, desempenho, estabilidade)

| Barra | Onde estamos | De onde vem |
|---|---|---|
| **História** | Primeiras missões: capítulo 1 (casa do Jason, missão "Gone Fishing") e mundo aberto livre | save Casa Jason incluído |
| **Gráficos** | Perfil Series S completo: mundo, trânsito e iluminação do console. Diferenças: resolução interna menor (FSR 4) e menos detalhe ao longe (`VICTORY_LOD_SCALE=0.5`) | configuração em `extremista\jogar-extremista.ps1` |
| **Desempenho** | **27,9 fps reais de média jogando** (83 min no mundo, 05/12; ~56 na tela com Frame Generation). Cidade pesada parado: ~28 | log do jogo, uma amostra a cada 5 s |
| **Estabilidade** | **Mais de 4 h jogadas sem o jogo fechar sozinho**: 3h34 seguidas (04/12) e 2h29 (05/12); somando 4 sessões, 5h47 no mundo (4h30 com a janela em foco), sem erro e sem reset da placa de vídeo | logs do jogo e Visualizador de Eventos do Windows |

Sessão por sessão em [docs/extremista-medicoes.md](docs/extremista-medicoes.md#sessões-longas).

### English summary

extreme is a fork of **ReVIctory 0.5.0** (itself based on **VIctory**) tuned for **AMD Radeon 8 GB + Intel CPUs**,
running the Xbox Series (Scarlett) dump of GTA 6 on Windows with the **Series S** profile. The title's x86-64 PE32+
code runs natively; the engine reimplements the console platform (HLE of XGameRuntime, xmem, DirectStorage),
translates D3D12.X command lists to host D3D12 and converts the console shaders (DXIL + RDNA2/GFX10) to host DXIL.

- Measured on an i5-12400F + RX 7600 8 GB: ~28 real fps in the heavy city (~56 shown with FSR frame generation),
  35–37 real fps while flying; the bottleneck is the CPU (~10 of 12 logical cores busy).
- Long sessions: 3h34 in one go, 5h47 in the world across 4 sessions (Dec 4–5), no crash and no GPU reset;
  27.9 real fps average while playing (83 min in the world); story reached: chapter 1, first missions.
- Light on mid-range PCs: ~5.5 GB of VRAM (capped at 80% of the card), nothing spilled to system RAM. On the same PC,
  larp 1.1.6-amd gets ~4 more fps standing but uses ~7.2 GB of VRAM plus ~1.7 GB spilled to shared system memory.
- Our changes: ported upstream PRs (#41, #51, #69, #77, #113), ReVictory-RDNA3 fixes, an 8 GB VRAM profile,
  a 27.4 ms frame cap for 75 Hz FreeSync, and a Windows launcher with save backups.
- No game files are included. Build: `cargo build --locked --release -p victory`; tests: `cargo test --locked --workspace`.

## Aviso: uso não comercial e detentores de direitos

O extreme é um projeto educacional e de pesquisa de interoperabilidade, **estritamente não comercial**
(sem doações, sem anúncios e sem acesso pago). Não contém nenhum arquivo do jogo (executáveis, assets ou chaves
de criptografia); cada pessoa usa a própria cópia, obtida legalmente. As únicas DLLs incluídas são as
redistribuíveis da AMD (FidelityFX) e da NVIDIA (Streamline), como no ReVIctory, além de um save de partida.

Se algum detentor de direitos tiver qualquer preocupação ou quiser a remoção de algum material, escreva para
**isadorachata13@hotmail.com** e atenderemos prontamente, sem contestação.

### Non-Commercial & Rights-Holder Notice

extreme is a strictly non-commercial educational and interoperability research project (no donations, ads,
or paid access). It contains no files from the game (no executables, assets or decryption keys); everyone uses
their own lawfully obtained copy. The only bundled DLLs are AMD FidelityFX and NVIDIA Streamline
redistributables, as in ReVIctory, plus one save file. If any rights holder has concerns or requests removal of
any material, please contact **isadorachata13@hotmail.com** and we will comply promptly and without dispute.

## Base do projeto (créditos)

O extreme **não foi feito do zero**. A base é:

| Camada | Projeto | Autor |
|---|---|---|
| Base direta | **ReVIctory 0.5.0** — <https://github.com/ReTerryDavis/ReVIctory> | ReTerryDavis e contribuidores |
| Base do ReVIctory | **VIctory** — <https://github.com/Marvisak/VIctory> | Marvisak e contribuidores |

Todo o motor (carregador, tradução de shaders, GPU, HLE, FSR/FG, bench, `scripts\play.ps1`) é do ReVIctory/VIctory.
O que é nosso: as correções portadas e ajustes listados abaixo, a configuração para este hardware e o launcher.
O README original do ReVIctory está em [README-ReVIctory.md](README-ReVIctory.md).

Também portamos código destes projetos (créditos a eles):
- **Pull requests do ReVIctory** (#41, #51, #69, #77, #113)
- **ReVictory-RDNA3** (VGLALALA) — #48, #55, ef81a86, 676f08c, b7eb289
- **MiniVI** (Androtim) — origem do #69 e #77
- **Port Gellhorn** — patch SSE4a e "quiet watch"

## O que mudou em relação ao ReVIctory 0.5.0

### Código
| Mudança | Onde | Chave |
|---|---|---|
| Agility SDK 1.620 (SDK_VERSION 621 → 620) | `apps\victory\src\main.rs` | — |
| Esconder o cursor do mouse no jogo | `gameinput.rs`, `lifecycle.rs` | `VICTORY_HIDE_CURSOR=1` |
| Ritmo do Frame Generation ajustado | `victory-gpu\src\framegen.rs` | — |
| Gravação dividida entre threads (PR #51) + PR #41 | `list.rs`, `thin.rs`, `draw.rs`, `shadow.rs`, `live.rs` | `VICTORY_THIN_SPLIT=1` |
| Orçamentos de páginas pelo tamanho da placa — 8 GB usa 1 GiB de páginas de RT (PR #77) | `memory.rs` | — |
| Baixar níveis de mip das texturas (PR #69) | `resource.rs` | `VICTORY_TEXTURE_MIP_DROP=1` |
| Liberar janelas de memória da placa quando paradas | `victory-gpu` | `VICTORY_CARD_WINDOWS_IDLE=1` |
| Patch SSE4a do console (Gellhorn) | `victory-loader\src\console_insn.rs` | `VICTORY_PATCH_SSE4A=0` desliga |
| "Quiet watch" (Gellhorn) | `watch.rs`, `xmem.rs` | `VICTORY_ASK_SLEEP=1` |
| BAR share (RDNA3 #48), guarda handed-one / refresh grande / limite AMD (ef81a86) | `inplace.rs`, `prep.rs`, `refresh.rs`, `make.rs` | `VICTORY_WINDOWS_BAR_SHARE`, `VICTORY_HANDED_ONE`, `VICTORY_REFRESH_BIG_FANOUT`, `VICTORY_SLOW_CAP_AMD` |
| Decodificação BC7 rápida (RDNA3 #55) | `bcpack` | `VICTORY_BCPACK_FAST_BC7=1` |
| Extras do recompilador (676f08c + b7eb289) | `victory-recomp` | `VICTORY_RECOMP_RENDER_EXTRA=1` |
| Chaves RAGE9 de qualidade (PR #113, **desligadas por padrão**) | `victory-loader\src\detail.rs` | `VICTORY_SHADOW_CASCADES`, `VICTORY_WORLD_DIST_SCALE`, `VICTORY_TREE_TESS`, `VICTORY_LOW_VOLUMETRIC`, `VICTORY_LOW_SHADOWS`, `VICTORY_SHADOW_DIST` |
| Gancho de PGO no bench | `victory-hle\src\bench.rs` | só com `--cfg victory_pgo` |

### Configuração usada (`extremista\jogar-extremista.ps1`)
- **Series S sempre**, saída 1920x1080 em janela sem borda.
- **FSR 4 (performance) + Frame Generation** (`-Fsr3` troca para FSR 3.1: ~+1 fps, imagem um pouco pior).
- Teto de **36,5 fps reais / 73 na tela** (`VICTORY_FRAME_INTERVAL_MS=27.4`), dentro do FreeSync de 75 Hz.
- `VICTORY_LOD_SCALE=0.5`, `VICTORY_INPLACE=2`, `VICTORY_CARD_WINDOWS_MB=2048`, `VICTORY_TITLE_TEX_POOL_MB=3072`.
- VRAM para placa de 8 GB: `VICTORY_VRAM_TARGET_PERCENT=80`, `VICTORY_TEXTURE_ROOM_PERCENT=88`
  (evita a queda de fps em sessões longas por falta de VRAM).
- `VICTORY_THIN_THREADS=6`, `VICTORY_THIN_SPLIT=1`, `VICTORY_ASK_SLEEP=1`, `VICTORY_HIDE_CURSOR=1`,
  `VICTORY_TEXTURE_MIP_DROP=1`, `VICTORY_CARD_WINDOWS_IDLE=1`, `VICTORY_BENCH_COORDS=1` (posição no log a cada 5 s).

### Resultados medidos neste PC
- Cidade pesada, parado (~6,8 mil draws): **~28 fps reais** (~56 na tela com FG).
- Voando pela cidade (~3 mil draws): **~35–37 fps reais**.
- O gargalo é a CPU: na cena pesada o processo usa ~10 dos 12 núcleos lógicos.
- Testado sem ganho (não use): `target-cpu=native`, LTO "fat", `VICTORY_SUBMIT_FRAMES=2`, `VICTORY_SUBMIT_DEPTH`,
  `VICTORY_LEVELS_ON_DEMAND` (estoura a VRAM), FG em compute assíncrono (PR #87).
- Método, números completos e comparação com a larp: [docs/extremista-medicoes.md](docs/extremista-medicoes.md).

## Como funciona (resumo técnico)

O executável do Xbox Series é uma imagem x86-64 (PE32+) feita para o Zen 2 do console, então o código do jogo
roda **nativo**, sem emulação de CPU. O que muda é a plataforma por baixo, que o motor (do VIctory/ReVIctory)
reimplementa:

| Parte | Crate | O que faz |
|---|---|---|
| Carregador | `victory-pe`, `victory-loader` | lê a imagem PE32+, aplica as relocações, prepara o TLS e resolve os imports (IAT) do jogo |
| Sistema do console (HLE) | `victory-hle` | implementação própria da API que o jogo importa: XGameRuntime (GameInput, saves, usuário), xmem (memória), DirectStorage, áudio XMA2, vídeo Bink, rede e armazenamento |
| GPU | `victory-gpu` | traduz as command lists e os descriptor heaps do D3D12.X do console (`d3d12_xs`) para o D3D12 do PC, junto com a memória da GPU, o FSR e o Frame Generation |
| Shaders | `victory-shader`, `victory-dxil` | converte os shaders do Xbox (contêiner DXBC/DXIL com código GFX10/RDNA2 pré-compilado) em DXIL para o PC, com cache de pipelines |
| Formatos | `victory-formats` | texturas com tiling/swizzle do console, BCPack, codecs de áudio |
| Recompilação | `victory-recomp` | recompila em Rust as funções mais quentes do jogo (tabelas de descritores, memória, render, culling, streaming) |
| Dados do jogo | `victory-game`, `victory-pipeline` | contêineres RPF9 do jogo e conversão dos dados do seu dump para formatos do PC, num cache local (nada disso vai para o repositório) |

## Guia passo a passo (do zero até jogar)

Nada aqui depende de um PC específico: os caminhos são os seus. Todos os comandos são para o **PowerShell**
(menu Iniciar → digite *PowerShell*).

### 1. O que você precisa
- Windows 10 ou 11 de 64 bits, processador com AVX2 (**Intel** de 4ª geração em diante — o foco).
- Placa de vídeo **AMD Radeon com 8 GB** (testado na RX 7600), com o driver AMD atualizado.
- 32 GB de RAM e arquivo de paginação do Windows de 32 GB ou mais (evita travadas e falta de memória).
- Seu próprio dump do jogo (a pasta com o `game_scarlett_master.exe`).
- Uns 15 GB livres (compilação + cache de shaders).

### 2. Instalar as ferramentas (só uma vez)
Git, Rust e o compilador C++ da Microsoft:

```powershell
winget install --id Git.Git -e
```
```powershell
winget install --id Rustlang.Rustup -e
```
```powershell
winget install --id Microsoft.VisualStudio.2022.BuildTools -e --override "--passive --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

Depois **feche e abra o PowerShell de novo**.

### 3. Baixar o extreme
Escolha uma pasta sua (aqui, `C:\extreme`):

```powershell
git clone https://github.com/extremista13/extreme C:\extreme
```

(ou, no GitHub, **Code → Download ZIP** e extraia onde quiser). Os passos seguintes são feitos **dentro
dessa pasta**:

```powershell
cd C:\extreme
```

### 4. Compilar (alguns minutos na primeira vez)

```powershell
cargo build --locked --release -p victory
```

O resultado é `target\release\victory.exe`.

### 5. Agility SDK do D3D12 (obrigatório no Windows 10)
Baixe o pacote **Microsoft.Direct3D.D3D12** versão **1.620.x** em
<https://www.nuget.org/packages/Microsoft.Direct3D.D3D12> (botão *Download package*). O `.nupkg` é um zip:
renomeie para `.zip`, extraia e copie `build\native\bin\x64\D3D12Core.dll` para a pasta
`target\release\D3D12\` (crie a pasta `D3D12`). Sem isso o Windows 10 recusa os shaders do jogo.

### 6. Preparar os shaders (só na primeira vez, de 10 min a ~1 h)

```powershell
powershell -ExecutionPolicy Bypass -File extremista\jogar-extremista.ps1 -Preparar
```

Na primeira execução abre uma janela para você **escolher o `game_scarlett_master.exe`** do seu dump.
A escolha fica gravada no `victory.toml` (na raiz do projeto, só no seu PC). Depois ele traduz os shaders e
aquece os pipelines. Sem esse passo o jogo engasga muito nas primeiras horas. Repita depois de atualizar.

### 7. Criar o atalho na área de trabalho
Clique duas vezes em **`extremista\criar-atalho.cmd`**, ou:

```powershell
powershell -ExecutionPolicy Bypass -File extremista\criar-atalho.ps1
```

Aparece o atalho **GTA 6 - extreme** (com o ícone do projeto) na área de trabalho.

### 8. Jogar
Abra o atalho. Em **Começar em**, escolha:

| Opção | O que faz |
|---|---|
| **Início** | Seus saves (ou um jogo novo). Faz backup dos saves antes de cada partida. |
| **Save Casa Jason** | Começa no capítulo 1 (casa do Jason, missão "Gone Fishing") numa **pasta de dados separada**: seus saves não são tocados. Cada vez que você escolhe esta opção, volta para o começo da casa do Jason; o progresso anterior deste modo vai para o backup. |

Clique em **JOGAR**. Se o jogo ainda não foi escolhido, o launcher pede o `game_scarlett_master.exe`.
Ele fecha sozinho quando a janela do jogo aparece. No jogo, use **Continuar / Carregar** para entrar no save.

Botões: **Backup dos saves** (na hora), **Pasta dos saves**, **Logs**. `Esc` ou ✕ fecha.

### Onde ficam as coisas
| O quê | Onde |
|---|---|
| Jogo escolhido | `victory.toml` → `game_dir` (trocar: `extremista\escolher-jogo.ps1`) |
| Saves | `%LOCALAPPDATA%\revictory\data\7952987A\saves` (ou o `data_dir` do seu `victory.toml`) |
| Modo Casa Jason | `%LOCALAPPDATA%\revictory\casa-jason` |
| Backups dos saves | `%LOCALAPPDATA%\revictory\backup-saves` |
| Logs | `%LOCALAPPDATA%\revictory\logs` |
| Uso de GPU/VRAM (a cada 30 s) | `extremista\monitor-gpu\` |

### Sem o launcher (pelo PowerShell, na pasta do projeto)

```powershell
powershell -ExecutionPolicy Bypass -File extremista\jogar-extremista.ps1
```
```powershell
powershell -ExecutionPolicy Bypass -File extremista\jogar-extremista.ps1 -Save casa-jason
```

`-Fsr3` usa FSR 3.1 em vez do FSR 4 (~+1 fps, imagem um pouco pior).

### Dicas e problemas comuns
- **Não julgue o fps pela introdução nem pelos primeiros minutos**: o jogo ainda está carregando e preparando.
- Feche navegador, outros jogos e programas com aceleração de vídeo: disputam os 8 GB de VRAM.
- Janela de outro programa por cima do jogo custa ~2 fps.
- **Monitor de 60 Hz**: em `extremista\jogar-extremista.ps1` troque `VICTORY_FRAME_INTERVAL_MS = '27.4'` por
  `'33.4'` (30 fps reais / 60 na tela com Frame Generation). O padrão é para 75 Hz (36,5 / 73).
- "O jogo não abriu em 5 min": clique em **Logs** e veja o arquivo mais novo.
- Fundo do launcher: o padrão é um degradê; para usar uma imagem sua, ponha `fundo.jpg` em
  `extremista\launcher\` (recorte 1440x900 a partir do canto superior esquerdo).
- **Atualizar**: `git pull` na pasta do projeto, compile de novo (passo 4) e prepare os shaders (passo 6).

## Testes

O código tem cerca de **1.770 testes unitários** (`#[test]`), herdados do VIctory/ReVIctory: carregador PE32+,
HLE, tradução da GPU, shaders/DXIL e formatos de textura. Eles não precisam de nenhum arquivo do jogo:

```powershell
cargo test --locked --workspace
```

Para um crate só (mais rápido), por exemplo os shaders: `cargo test --locked -p victory-shader --lib`.

## Licença

GPL-3.0, a mesma do ReVIctory e do VIctory (ver [LICENSE](LICENSE)). As mudanças estão descritas acima.
