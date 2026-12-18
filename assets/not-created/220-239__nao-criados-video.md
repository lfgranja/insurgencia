# 220–239 — Assets NÃO criados: vídeo / sequências / motion

> Auditoria em **2026-12-12 09:49–09:53 -04** (rechecagem do spike às 09:53).
> Escopo: briefings `docs/research/briefings-assets-2026-12-12/220–239` (20 peças).
> Nenhum vídeo foi renderizado ou criado por esta auditoria.

## Resumo

- **CRIADO-FORA: 0** — `find` por `*.mp4/*.webm/*.mov/*.gif` fora de `target/` = **0 arquivos**.
  O spike 006 (`tools/spike-captura/`, outra sessão) existe só como fonte no momento da auditoria:
  `src/main.rs` (6038 B, 12/12 08:47) + `Cargo.toml` (330 B, standalone, fora do workspace) —
  **sem `frame.png`, sem `frame-*.png`, sem MP4**. O código pede 5 frames 1920×1080 via
  `Screenshot::image` + `save_to_disk` (linhas 69–88), mas nenhum frame havia sido gerado até 09:53.
- **NAO-CRIADO: 2** (237, 238) — não exigem captura de gameplay: o logo-mestre existe
  (`assets/core/ui/marca/*lockup*.svg/png`, 9 SVG) e os tokens-base existem
  (`assets/core/ui/tokens.json`, sem chaves de motion). Faltam a composição do sting e a spec de motion.
- **BLOQUEADO: 18** (220–236, 239) — o cliente **não tem sistema de sequências/câmera roteirizada**:
  só a câmera fixa `transformar_camera()` (`crates/cliente/src/main.rs:189-193`, spawn único `:569-571`),
  nenhum `Screenshot`/trilha/cutscene no cliente (grep: apenas `desafio.capturada` = bool de ilha, `:1617`).
  Somam-se **0 arquivos glTF/GLB e 0 de áudio** em `assets/` (assets 040–095 e 140–166 ausentes;
  `assets/modulos/insurgencia-vanilla/` só tem READMEs) — sequências não têm o que filmar.
  `cargo check -p insurgencia-cliente` lançado nesta auditoria ficou **em fila por lock** com
  checks paralelos de outras sessões **[NV]**; o bloqueio acima independe desse resultado.
- **Ferramentas (web primária, 12/12/2026):** Hyperframes **Apache-2.0** segue publicado
  **[EV]** https://github.com/heygen-com/hyperframes/blob/main/LICENSE — mas a CLI **não está instalada**
  localmente (`which hyperframes` vazio). FFmpeg **LGPLv2.1+** **[EV]** https://ffmpeg.org/legal.html —
  presente local: `/usr/bin/ffmpeg` 8.1.3 + `ffprobe`. Logo, o único próximo passo destravado sem
  gameplay é o 237 (instalar/pinar Hyperframes ou compor com FFmpeg sobre o SVG-mestre).

## Inventário

| ID | peça | status | evidência | depende | próximo passo | bloqueador |
|---|---|---|---|---|---|---|
| 220 | Biblioteca-mestra de capturas in-engine | BLOQUEADO | 0 vídeos/frames no repo (09:49); spike 006 sem frames (09:53) | Spike 006; sistema 221–228 | Concluir spike 006 (validar frames/hash) e só então montar gabarito de captura | Sem spike validado nem sistema de sequências; sem assets 040–095 p/ filmar |
| 221 | Loop de tela-título + vinheta de abertura | BLOQUEADO | Cliente sobe direto no mundo; câmera fixa única (`main.rs:189-193,569-571`) | 220; telas 207–218; ambiente 080–095 | Criar tela-título (207) + sistema único de sequências | Sem tela-título nem Ilha Central final (080–095 ausentes: 0 glTF) |
| 222 | Vinhetas das 12 ilhas ×12 | BLOQUEADO | Ilhas do cliente são primitivas procedurais; 0 glTF em `assets/` | 221; ambiente 080–095; props 040–051 | Template 221 + instanciar âncoras por ilha | Ambiente/props 040–095 não criados |
| 223 | Sequência “entrar no desafio” | BLOQUEADO | Transição atual é HUD de texto/polling; sem trilha de câmera no cliente | 221; prompt F 010–024; props 040–051 | Molde único sobre o sistema 221 | Sistema 221 inexistente; props 040–051 ausentes |
| 224 | Sequência sincronia (sucesso/falha-gás) | BLOQUEADO | Sincronia só na sim/HUD-texto; sem VFX-gás/clipes em `assets/` | 221, 223; placa 040–051; VFX 055–066; clipes 030–035 | 2 trilhas sobre o molde 223 quando VFX/clipes existirem | VFX 059/clipes 030–035 e sistema 221 ausentes |
| 225 | Sequência conversão por propaganda | BLOQUEADO | Conversão só textual; súditos sem visual em `assets/` (0 glTF) | 221; VFX 055–066; súdito 070–079; cartazes 178–189 | Trilha de conversão/reversão sobre o molde 223 | Súdito/VFX/cartazes e sistema 221 ausentes |
| 226 | Sequência da greve | BLOQUEADO | Máquinas/sabotagem só como regra/HUD; 0 arquivos de máquina em `assets/` | 221; máquinas 100–110; VFX 055–066; trabalhadores 070–079 | Trilha única de 3 estados da máquina | Máquinas 100–110 e sistema 221 ausentes |
| 227 | Sequência autogestão Ilha Central | BLOQUEADO | Ilha Central é primitiva procedural; fim de partida textual | 221; Ilha Central/3 Nós 080–095; bandeiras 040–051; pulso 055–066 | Trilha final sobre moldes 222/223 | Ilha Central 093 e sistema 221 ausentes |
| 228 | Telas animadas vitória/derrota | BLOQUEADO | Fim de partida = texto de HUD no cliente procedural | 221, 227; telas 207–218; tokens 010–024 | 2 telas (transição ≤300 ms + loop 221/227) | Telas 207–218 e sequências 221/227 ausentes |
| 229 | Trailer principal 60–90 s | BLOQUEADO | 0 MP4/WebM no repo (find 09:49); categoria vídeo vazia | 220–228; logo 001–002; áudio 140–166 | Capturar takes 220 aprovados → Hyperframes (cards) → FFmpeg | Depende de tudo: sequências, assets e áudio inexistentes |
| 230 | Teasers 15 s vertical/horizontal | BLOQUEADO | Sem master 229, sem teaser em disco (find = 0) | 229; 237; 220–228 | Reframing roteirizado do master aprovado | Master 229 inexistente |
| 231 | Cortes 6 s/30 s + microtrailer Steam | BLOQUEADO | Sem master/contact-sheet em disco | 229; 237 | Edição a partir do master 229 com QC 1 fps | Master 229 inexistente |
| 232 | Clips de devlog por sistema | BLOQUEADO | Sem clips nem molde Hyperframes no repo | 220–228; biblioteca 220; áudio/legendas 140–157 | Molde único reutilizável após biblioteca 220 | Sequências 220–228 e áudio ausentes |
| 233 | 5 tutoriais externos opcionais | BLOQUEADO | Sem tutoriais em disco; onboarding in-game não existe ainda | 220–228; 232; legendas 140–157 | Roteiros ×5 sobre o molde 232 | Capturas limpas e molde 232 ausentes |
| 234 | Exportador replay→vídeo | BLOQUEADO | Sem replay, sem spike validado, sem MP4 (find = 0) | Spike 006; 220–228; replay (telas 215) | Pipeline re-sim→captura→legenda do log após spike 006 | Replay e captura determinística inexistentes |
| 235 | GIFs/WebM p/ docs | BLOQUEADO | 0 GIF/WebM no repo (find 09:49) | 229; 220–228; 234 | Lote WebM+GIF a partir de cenas capturadas | Master/capturas inexistentes |
| 236 | Pôster/thumbnail do trailer | BLOQUEADO | 0 frames de trailer extraíveis (sem MP4 no repo) | 229 (pré-cards); key art 178–189 (ref.) | Extrair 3 candidatos do master pré-cards | Master 229 inexistente |
| 237 | Sting de logo + end slate | NAO-CRIADO | Logo-mestre **existe**: `assets/core/ui/marca/lockup-*.svg/png` (9 SVG); nenhum sting/slate em disco | 001–002 (logo travada) | Compor sting Hyperframes sobre o SVG-mestre (CLI Hyperframes a instalar/pinar; ou FFmpeg local) | Nenhum bloqueador de gameplay — só falta montar; CLI Hyperframes não instalada |
| 238 | Tokens de motion de UI | NAO-CRIADO | `assets/core/ui/tokens.json` sem chaves de motion (só cores/tipografia/espaçamentos/raios/bordas/alvos/temas) | Tokens 010–024; sequências 220–228 | Adicionar seção motion (duração/easing/distância/reduzir-movimento) ao `tokens.json` | Spec não escrita; consumo pleno aguarda 220–228, mas o arquivo é criável já |
| 239 | Kit de imprensa (vídeo) | BLOQUEADO | Sem masters/B-roll aprovados em disco (find = 0 vídeos) | 229, 230, 232, 234, 236, 237; distribuição 240–254 | Curadoria + hashes após QC verde de 229–237 | Nenhum arquivo aprovado p/ curar; depende da cadeia toda |

## Contagens

| Status | Qtd | IDs |
|---|---|---|
| CRIADO-FORA (só evidência fora do pacote) | 0 | — spike 006 sem `frame.png`/MP4 até 09:53 -04 de 12/12/2026 |
| NAO-CRIADO | 2 | 237, 238 |
| BLOQUEADO | 18 | 220–236, 239 |
| **Total** | **20** | 220–239 |

## Método (reprodutível)

```bash
find . -path ./target -prune -o -type f \( -iname '*.mp4' -o -iname '*.webm' -o -iname '*.mov' -o -iname '*.gif' \) -print 2>/dev/null | grep -v '^./target'  # → 0
ls -laR tools/spike-captura/   # → só src/main.rs + Cargo.toml (sem frame.png/mp4) @09:49 e @09:53 -04
grep -rn -i 'camera|sequenc|cinematic|cutscene|screenshot' crates/cliente/src/  # → só câmera fixa + 'capturada' (ilha)
find assets -type f \( -iname '*.gltf' -o -iname '*.glb' -o -iname '*.ogg' -o -iname '*.wav' \)  # → 0
which ffmpeg ffprobe hyperframes  # → ffmpeg/ffprobe 8.1.3 sim; hyperframes não
```
