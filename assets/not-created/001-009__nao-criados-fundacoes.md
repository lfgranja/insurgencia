# 001–009 — Auditoria de assets NÃO criados (fundações)

> Data da auditoria: 12/12/2026 · Escopo: briefings `001`–`009` em
> `docs/research/briefings-assets-2026-12-12/` (cabeçalho + §3 Entregáveis de cada
> um) e índice `000__INDICE-ordem-de-criacao.md` (bloco 001–009).
> Inventário real: `find assets/ tools/ docs/brand docs/governance/spikes -type f`
> = **336 arquivos** (214 em `assets/`, 116 em `tools/`), conferido item a item —
> nenhum resumo de produtor anterior foi aceito sem abrir o arquivo.
> Verificações locais executadas nesta auditoria **[EV local]**: `command -v`
> (blender/inkscape/gltf-validator/toktx/basisu AUSENTES; ffmpeg presente),
> dimensões/contêineres via PIL (marca/favicon/app), `Validator` do manifesto
> (`python3 scripts/ci/check_asset_manifest.py` → REPROVADO, entradas=1,
> erros=165 órfãos), grep de integração de ícone em `crates/cliente/src/`.
> Web (só o caminho de produção dos itens faltantes): busca retornou 429, então
> confirmação por fetch direto em páginas primárias — Blender
> (`download.blender.org/release/`), Inkscape (`inkscape.org/release/`),
> glTF-Validator e KTX-Software (GitHub Khronos), hanabi (docs.rs/crate).
> Este arquivo é o único artefato desta auditoria: nenhum asset, manifesto,
> código ou briefing foi criado/editado.

## Resumo (contagens)

- **73 subitens auditados** (desdobramentos parciais separados como linhas próprias).

| Status | Qtd |
|---|---:|
| CRIADO-EMBARCADO | 25 |
| FORA-DO-PACOTE (só em `tools/`) | 11 |
| PARCIAL | 14 |
| PLANEJADO (existe, estado provisório) | 2 |
| NAO-CRIADO | 15 |
| BLOQUEADO | 6 |
| **Total** | **73** |

Leitura rápida: a fundação documental/visual (001, 002, 003-árvore, 008, 009-PNGs)
está majoritariamente **criada no disco**, mas três dívidas transversais impedem
dizer "pacote pronto": (1) `assets/manifest.json` real tem **só 1 entrada** e o
validador reprova com 165 órfãos (fragmentos existem em `tools/`, não mesclados);
(2) lockups do 002 são **provisórios** (`<text>` sem contornos); (3) os spikes
004–007 **não têm build/run arquivado** (código e relatórios existem; execução,
skinning, sequência de captura e perna de textura/KTX2 faltam).

## Como ler os status

- **CRIADO-EMBARCADO** — arquivo presente em `assets/` ou `docs/` (ou no caminho
  de script do briefing, ex. 003-8), no nome/caminho do §3 ou equivalente verificado.
- **FORA-DO-PACOTE** — só existe em `tools/` (editável/mestre/evidência, por desenho
  do pipeline 003 ou por falta de mescla/export). Não é, por si, erro.
- **PARCIAL** — parte do subitem existe; o restante está nomeado na evidência.
- **PLANEJADO** — existe com estado provisório/planejado (ex.: lockups sem fonte real).
- **NAO-CRIADO** — buscado no disco e ausente.
- **BLOQUEADO** — execução depende de ferramenta/run/decisão ausente (motivo no campo).

## Tabela 001–009

| ID | entregável/subitem | status | evidência local (caminho buscado/ausente) | depende de | próximo passo viável | bloqueador |
|---|---|---|---|---|---|---|
| 001-1 | Brief `assets/art-direction-brief.md` (documento-tra trava) | CRIADO-EMBARCADO | `assets/art-direction-brief.md` presente (181 linhas; locks §2, paleta §3, forma §4) | — | registrar aprovação (001-1b) para destravar 010+ | nenhum p/ o arquivo |
| 001-1b | Aprovação formal do brief (QA §8: "002 só abre com brief aprovado") | NAO-CRIADO | grep `-i aprovad` em `assets/art-direction-brief.md` = 0 ocorrência substantiva; §9 mantém 4 pendências [NV] abertas | 001-1 | ato de aprovação datado no próprio brief ou em `docs/governance/` | decisão humana pendente |
| 001-2 | Tabela de tokens de paleta no mesmo arquivo (hex final, papel, pares, contraste medido) | CRIADO-EMBARCADO | brief §3: 19 tokens com hex/pares/razões; protótipo marcado "substituída em 001"; saída reprodutível citada `tools/originals/arte-001/contraste.py` (38 pares, 0 falhas) | GDD §13.3 (papéis) | nenhuma além de 001-1b | nenhum |
| 001-3 | Folha de linguagem de forma (1 pág. no brief; 4 silhueta + 4 material/luz; mini-diagramas vetoriais) | PARCIAL | brief §4 tem as 4+4 regras, mas os "diagramas" são esquema de caixas/setas em bloco de texto (linhas 96–101), não vetor desenhado | 001-1 | redesenhar os 4 mini-esquemas como SVG simples anexo ou aceitar texto como desenho | nenhum técnico; forma do artefato |
| 001-4 | Folha interna de referências / moodboard **não embarcado** (só URL+licença ou descrição textual) | FORA-DO-PACOTE | `tools/originals/arte-001/moodboard-referencias.md` presente; nenhuma imagem copiada p/ `assets/` (conferido no find) | 001-1 | manter fora do pacote (desenho correto) | nenhum |
| 001-4b | Snapshot de licença + hash **por item específico** do moodboard | NAO-CRIADO | moodboard R1/R2 = licença da biblioteca (CC0 Poly Haven/ambientCG) com "nenhum item baixado; escolha por item = [NV]"; nenhum id de item coletado | 001-4 | só coletar item quando uma textura real for escolhida (170+) | nenhum item ainda escolhido |
| 001-5 | Registro de decisões [NV] herdadas com dono | CRIADO-EMBARCADO | brief §9: 4 itens (âncora divergente, cor de equipe [NV], fonte display wordmark, sampler/VisibilityRange [NV]) com dono/faixa citados | 001-1 | resolver item 1 (reconciliação âncora×`origin/dev`) antes de casar token a constante | âncora ainda declarada divergente no texto |
| 002-1 | `marca-simbolo.svg` mestre (camadas nomeadas `fundo/ilhas-ou-barras/pontes-ou-radiais/centro/variante-16px`) | FORA-DO-PACOTE | `tools/originals/marca/marca-simbolo.svg` presente com os 5 `<g id>`; gerado por coordenadas via `gerar_marcas.py` (sem IA); comentário registra Inkscape ausente | 001 | nenhuma p/ existência; se exigir autoria Inkscape, reabrir no editor quando instalado | Inkscape ausente local (ver §Web) |
| 002-2 | `marca-simbolo-pequeno.svg` (variante reduzida §2.3) | FORA-DO-PACOTE | `tools/originals/marca/marca-simbolo-pequeno.svg` (+ `-escuro`) presente; pontes 68/512 declaradas no cabeçalho | 002-1 | nenhuma | nenhum |
| 002-3 | Candidatas `candidata-a/b/c.svg` (rodada não distribuída) | FORA-DO-PACOTE | `tools/originals/marca/candidata-a.svg`, `candidata-b.svg`, `candidata-c.svg` presentes | 001 | nenhuma (rodada encerrada) | nenhum |
| 002-3b | Folha de teste 16px/mono + veredito registrado (§8: ≥3 revisores independentes, teste de confusão) | PARCIAL | `tools/originals/marca/teste-16px.png` + `veredito-002.md` (vencedora A) existem; o próprio veredito declara **[NV]**: revisores independentes e confirmação de confusão não executados, um único inspetor | 002-3 | folha com ≥3 revisores não-autores + registro nominal/datado | sessão de revisão humana não realizada |
| 002-4 | Símbolo cor: `marca-simbolo-cor.svg` + `.png` 2048×2048 | CRIADO-EMBARCADO | `assets/core/ui/marca/marca-simbolo-cor.svg/.png` (PIL: 2048×2048) presentes | 002-1; tokens 001 | nenhuma (exceto órfão no manifesto, 003-2) | nenhum p/ o arquivo |
| 002-4b | Símbolo **cor sobre escuro** (reverso cromático §2.2) embarcado | FORA-DO-PACOTE | só `tools/originals/marca/marca-simbolo-cor-escuro.svg/.png` (2048) presente; nenhum arquivo equivalente em `assets/core/ui/marca/` | 002-1 | exportar cópia embarcada (há SVG+PNG prontos em tools) | nenhum técnico |
| 002-5 | Símbolo mono-preto: `.svg` + `.png` 2048×2048 | CRIADO-EMBARCADO | `assets/core/ui/marca/marca-simbolo-mono-preto.svg/.png` (2048×2048) presentes | 002-1 | nenhuma (exceto 003-2) | nenhum |
| 002-6 | Símbolo mono-branco (reverso): `.svg` + `.png` 2048×2048 | CRIADO-EMBARCADO | `assets/core/ui/marca/marca-simbolo-mono-branco.svg/.png` (2048×2048) presentes | 002-1 | nenhuma (exceto 003-2) | nenhum |
| 002-7 | Lockup horizontal cor / mono-preto / mono-branco (`.svg`+`.png` larg. 2048) **com fonte real convertida em contornos** | PLANEJADO | arquivos existem em `assets/core/ui/marca/lockup-horizontal-*.svg/.png` (PNG 2048×512), mas SVG traz comentário literal `LOCKUP PROVISORIO [NV ate 011]: <text> Oswald/'Noto Sans' fallback, glifos NAO convertidos em contornos` e PNGs usam Noto Sans Bold de sistema (`produzir_pngs_marca.py:18,125`) | 001; fonte display 011 (Oswald já vendorizada em `assets/fonts/oswald/`) | converter o nome em contornos a partir da Oswald-Bold vendorizada e reexportar SVG+PNG | fonte display travada não aplicada; Inkscape ausente p/ outline manual |
| 002-8 | Lockup empilhado cor / mono-preto / mono-branco (`.svg`+`.png` 2048×2048) idem | PLANEJADO | `assets/core/ui/marca/lockup-empilhado-*.svg/.png` (2048×2048) presentes; mesmo comentário provisório no SVG e texto PIL/Noto no PNG (`gerar_marcas.py:156`; `produzir_pngs_marca.py:137`) | idem 002-7 | idem 002-7 | idem 002-7 |
| 002-9 | Folha de marca 1 pág. PDF+PNG em `docs/` (símbolo+3 lockups, área livre, mínimos, proibições) | PARCIAL | `docs/brand/folha-de-marca.pdf/.png` presentes com proibições/área mínima no script gerador; porém os lockups impressos são os provisórios de 002-7/8 e a "1 aplicação real" do QA §8 não está registrada | 002-7; 002-8 | regenerar a folha após 002-7/8 finais; registrar 1 aplicação real (press kit 240+) | arrasta o provisório dos lockups |
| 002-10 | Aposentar `icon.svg` legado (robô Godot) quando símbolo+exports existirem | NAO-CRIADO | `icon.svg` na raiz presente e intocado (995 bytes, timestamp anterior aos assets; robô Godot legível no SVG) | 002 final + 008/009 apontando | substituir/remover só após 002-7/8 finais + merge do manifesto | lockups ainda provisórios |
| 003-1 | `assets/modulo.yaml` (`id/versao/protocolo`) | CRIADO-EMBARCADO | `assets/modulo.yaml`: `id: insurgencia-vanilla`, `versao: 0.1.0`, `protocolo: 1` | — | nenhuma | nenhum |
| 003-2 | `assets/manifest.json` — uma linha por arquivo embarcado + `sha256_conteudo` | PARCIAL | `assets/manifest.json` presente mas com **1 única entrada** (`assets/fonts/NotoSans-Regular.ttf`); validador hoje: `REPROVADO (entradas=1 erros=165)` — todos os binários de `assets/core/**`, fontes novas etc. estão órfãos **[EV local]** | 003-1; fragmentos 003-2b | mesclar fragmentos (003-2b), recalcular `sha256_conteudo` com `check_asset_manifest.calcular_sha256_conteudo` e rodar o validador até exit 0 | fragmentos não mesclados pelo integrador |
| 003-2b | Fragmentos de manifesto dos produtores (fora do pacote) | FORA-DO-PACOTE | `tools/originals/manifest-fragments/`: `001-002-008-009.json` (52), `003.json` (22), `007-010-012.json` (17), `013-024.json` (213) presentes, esquemas distintos por produtor | 003-2 | normalizar schemas e mesclar em `assets/manifest.json` (único ponto de merge) | schemas divergentes entre fragmentos |
| 003-3 | `assets/LICENSES/<SPDX-ID>.txt` (texto integral por licença usada) | CRIADO-EMBARCADO | `assets/LICENSES/OFL-1.1.txt`, `CC0-1.0.txt`, `CC-BY-4.0.txt`, `MIT.txt` presentes | 003-2 | snapshots novos só na aquisição de licença nova (procedimento 256) | nenhum p/ licenças atuais |
| 003-4 | `assets/REUSE.toml` (`version=1` + `[[annotations]]`) | CRIADO-EMBARCADO | `assets/REUSE.toml` presente (anotações `assets/fonts/**`, `assets/core/**`, `assets/modulos/**`, LICENSES) | 003-3 | ajustar só se diretório/licença novo entrar | nenhum |
| 003-5 | `assets/core/fontes/` (alvo dos primeiros embarques) | PARCIAL | diretório existe só com `README.md`; as 12 fontes reais vivem em `assets/fonts/<família>/` (decisão registrada no spike 007-parcial), fora de `core/fontes/` | 003-2 | decidir caminho canônico (raiz `fonts/` × `core/fontes/`) e alinhar README/cliente | dois destinos convivem; cliente carrega `fonts/NotoSans-Regular.ttf` da raiz |
| 003-5b | `assets/core/ui/` (alvo de embarque UI) | CRIADO-EMBARCADO | `assets/core/ui/` populado (marca, favicon, app, ícones, painéis, atlas, prompts, `tokens.json`) | 003-2 | nenhuma p/ existência (órfãos até 003-2) | manifesto (003-2) |
| 003-6 | `assets/modulos/<id>/{personagens,mapas,texturas,audio,ui,fontes,regras}/` (esqueleto do piloto) | CRIADO-EMBARCADO | `assets/modulos/insurgencia-vanilla/` com os 7 subdirs, cada um com `README.md` | 003-1 | nenhuma | nenhum |
| 003-7 | `assets/greybox/` sem binário, só README | CRIADO-EMBARCADO | `assets/greybox/README.md` presente; find confirma zero binários no diretório | — | nenhuma | nenhum |
| 003-8 | `scripts/ci/check_asset_manifest.py` — validador fail-closed (planejado no briefing) | CRIADO-EMBARCADO | `scripts/ci/check_asset_manifest.py` presente e executável; executado nesta auditoria (reprovou o manifesto real, ver 003-2) | 003-2 | nenhuma p/ existência; promover a gate CI é decisão separada | nenhum p/ o script |
| 003-9 | `docs/governance/asset-pipeline.md` (ordem QA, tetos, como registrar) | CRIADO-EMBARCADO | `docs/governance/asset-pipeline.md` presente (164 linhas; esquema travado, 13 passos, piloto 003) | 003-2; 003-8 | nenhuma | nenhum |
| 003-10 | Piloto 003 (1 GLB + 1 PNG sintéticos fora do pacote; hash→conversão→novo hash) | FORA-DO-PACOTE | `tools/originals/piloto-003/triangulo-teste.glb` + `piloto.png` + `gerar_piloto.py` presentes; `asset-pipeline.md:157-164` registra validação com manifesto temporário `planejado` | 003-8 | registrar o exercício de conversão com rehash se o QA §8 do 003 for cobrado ao pé da letra | conversão não evidenciada no registro |
| 004-1 | Projeto `tools/spike-gltf-*` (bancada fora do pacote) | FORA-DO-PACOTE | `tools/spike-gltf/Cargo.toml` (`bevy = "=0.20.1"`), `src/main.rs`, `gen_boneco.py`, `Cargo.lock` presentes | 003 | nenhuma p/ scaffold | nenhum |
| 004-2 | Boneco mínimo **em Blender** com rig `RI-HUM-01` reduzido (≥15 ossos, skin) | BLOQUEADO | `command -v blender` = AUSENTE hoje **[EV local]** (idem no relatório 004); GLB gerado é geometria fundida python sem `JOINTS/WEIGHTS` — relatório declara skinning **[NV]** | 004-1 | instalar Blender (caminho §Web) **ou** gerar GLB skinned sintético manual e declarar o desvio | Blender ausente na máquina |
| 004-3 | `boneco-teste.glb` + 3 clipes (`idle_teste/walk_teste/hit_teste`) | PARCIAL | `tools/spike-gltf/boneco-teste.glb` (12320 bytes, 372 tris, validator 0 erros) com os 3 clipes como canais de **nó** in-place; sem skin e sem evento de animação provado | 004-2 (p/ versão skinned) | fechar com 004-2 + evento; carga/blend dependem de 004-4b | arrasta 004-2 |
| 004-4a | Cena Bevy de bancada (código `Scene(0)`/`Animation(i)`/`AnimationPlayer`) | FORA-DO-PACOTE | `tools/spike-gltf/src/main.rs` (230 linhas, headless SubApps+pump+poll) presente | 004-1; 004-3 | nenhuma p/ código | nenhum |
| 004-4b | `cargo check` + run headless arquivados (veredito Scene/Animation/blend) | BLOQUEADO | relatório `docs/governance/spikes/004-spike-gltf-rig.md:81,97` = `PENDENTE-DE-EXECUÇÃO`; find hoje: sem `target/`, sem log de run em `tools/spike-gltf/` | 004-4a | `cargo check`/`cargo run` com `CARGO_TARGET_DIR` em disco (relatório registra `/tmp` tmpfs 4GB cheio → usar `~/.cache/...`) e colar saída literal no relatório | run nunca executado; incidente de espaço em `/tmp` registrado no relatório |
| 004-5 | Matriz de extensões preenchida com veredito **reproduzido** por linha | PARCIAL | relatório 004 §Matriz: 8 extensões confirmadas na **fonte pinada** (`bevy_gltf-0.20.1`), mas todas `[NV]` em runtime (nenhum GLB Draco/meshopt gerado) | 004-4b | gerar GLBs negativos (Draco etc.) e reproduzir rejeição QA/runtime | depende de 004-4b + fixtures negativos |
| 004-6 | Relatório do spike em `docs/research/` (passos, tempos de carga, tris) | PARCIAL | relatório existe em `docs/governance/spikes/004-spike-gltf-rig.md` (não no caminho `docs/research/`); tris 372 **[EV]**, validator exit 0 **[EV]** (`tools/spike-gltf/validator-report.json`); tempo de carga e vereditos de cena/clipe pendentes | 004-4b | preencher após o run; mover/copiar p/ `docs/research/` se o caminho do briefing for exigido | arrasta 004-4b |
| 005-1 | Relatório do spike em `docs/research/` (veredito GPU×CPU com números) | PARCIAL | `docs/governance/spikes/005-spike-particulas-hanabi.md` presente (não em `docs/research/`); veredito por efeito declarado incompleto, cargo check pendente | 005-4; 005-3 | fechar após 005-3/005-4 | arrasta 005-3 e 005-4 |
| 005-2 | Emissor GPU de teste (`bevy_hanabi`: burst de poeira + aerossol) | PARCIAL | `tools/spike-hanabi/src/main.rs` + `assets/gas-aerossol.effect` implementam **só o aerossol** (código + RON, vida 3s); burst de poeira não montado como emissor separado; runtime não executado (relatório: "`[NV]` runtime do asset") | 003; 005-4 | run visual/headless + screenshot a ~8m; acrescentar burst se o QA cobrar os dois | depende de 005-4 |
| 005-3 | Emissor CPU de teste (folhas `Mesh3d` flutter/pouso 33–60) | NAO-CRIADO | busca em `tools/spike-hanabi/` = só `Cargo.toml`, `src/main.rs`, `gas-aerossol.effect/.params.json`, `radial.png`; relatório 005: "emissor CPU fora do recorte executado" | 003 | implementar folhas CPU (33–60) com pouso em 3 amostras (§8) | nenhum técnico; recorte do executor anterior |
| 005-4 | Registro de compilação contra o pin `=0.20.1` (log `cargo check` com hanabi 0.20) | BLOQUEADO | `Cargo.toml` do spike pina `bevy_hanabi = "=0.20.0"`, mas relatório 005:50 = `PENDENTE-DE-EXECUÇÃO`; find hoje: sem `target/` nem log em `tools/spike-hanabi/` | 005-2 | `cargo check` contra o pin e arquivar saída literal (passa/reprova binário) | run nunca executado |
| 005-5 | Textura radial de teste 64×64 PNG (descartável) | FORA-DO-PACOTE | `tools/spike-hanabi/assets/radial.png` presente (PIL hoje: 64×64) | nenhum | nenhuma | nenhum |
| 006-1 | Relatório do spike em `docs/research/` (janela×headless, frames, tempos, hashes) | PARCIAL | `docs/governance/spikes/006-spike-captura-video.md` presente (não em `docs/research/`); todos os vereditos §8 = `[NV]`/`PENDENTE-DE-EXECUÇÃO` | 006-2; 006-4 | fechar após run + sequência | arrasta 006-2 |
| 006-2 | Sequência de prova ≥300 frames PNG 1920×1080 (10s@30) fora do pacote | BLOQUEADO | `tools/spike-captura/src/main.rs` prevê só `FRAMES=5` headless; find hoje em `tools/spike-captura/` = só `Cargo.toml`+`src/main.rs` (zero PNG, zero log, sem `target/`) | 006-4 | `cargo run` headless, subir p/ ≥300 frames, contar PNGs e amostrar SHA-256 | run nunca executado |
| 006-3 | Vídeo de prova encodeado localmente (MP4 do take) | NAO-CRIADO | find `*.mp4` em `tools/spike-captura/` = 0; relatório 006 prevê encode de 1 frame (nem isso executado); ffmpeg 8.1.3 presente **[EV local]** | 006-2 | `ffmpeg` PNG→MP4 após 006-2 + `ffprobe` arquivado | arrasta 006-2 |
| 006-4 | Caderno de bancada (modo captura serializando `ScreenshotCaptured`) | PARCIAL | `tools/spike-captura/src/main.rs` (182 linhas) implementa só o caminho **headless** (render target 1920×1080, pump+poll); caminho de janela não implementado/executado (relatório 006:43) | 003 | run headless (006-2); janela só se o veredito headless falhar | depende de 006-2 p/ evidência |
| 006-5 | Tabela de custo (ms/frame captura+readback+disco, GB/take, `--minimizado`) | NAO-CRIADO | relatório 006 §Veredito: custo = `PARCIAL/PENDENTE`, sem ms/frame nem extrapolação p/ 30s; nenhum log com tempos no disco | 006-2 | extrair tempos do run e extrapolar 900 frames/30s | arrasta 006-2 |
| 007-1 | Relatório do spike em `docs/research/` (matrizes textura/fonte) | PARCIAL | existe `docs/governance/spikes/007-spike-fontes-parcial.md` cobrindo **só a perna de fontes**; o próprio cabeçalho declara a perna textura/KTX2 **não executada**, segue `[NV]` | 007-2; 007-3; 007-4 | completar com a perna de textura (007-2/3) e unificar o relatório | arrasta 007-3 |
| 007-2 | Cubo-teste texturizado diff+nor+rough 512²/1024² (PNG embutido no GLB; normal GL≠sRGB; tile 3×3 sampler/repeat) | NAO-CRIADO | find `*.ktx2`/`*cubo*` em `assets/ tools/` = 0; nenhum GLB de textura/foto comparativa; relatório 007 linhas 5–7 declara **[NV]** explícito | 003; validator (004) | bancada: cubo CC0 diff/nor/rough → GLB PNG embutido → foto antes/depois + tile 3×3 (pode reaproveitar boneco/validator do 004) | nenhum técnico nomeado; executor anterior só fez fontes |
| 007-3 | Mesma textura como **KTX2 externo** (encoder escolhido) + tabela bytes×tempo | BLOQUEADO | nenhum `.ktx2` no disco; `command -v toktx/basisu` = AUSENTES hoje **[EV local]**; encoder existe na fonte primária (KTX-Software, §Web) | 007-2 | obter encoder Khronos (`ktx create`/`toktx` conforme versão), arquivar licença, gerar KTX2 e medir 5× tempo de carga frio | encoder ausente localmente |
| 007-4 | Fonte de teste pt-BR/DE (string §3 renderizada em 3 tamanhos) | PARCIAL | auditoria cmap em `tools/originals/fontes-007/auditoria-glifos.md`: 12 TTFs com pt-BR/DE completos, setas ↑↓←→ ausentes em 9/12; porém render em engine/smoke 18–72px segue `[NV]` (só fontTools/Pillow) | 003 | smoke no cliente minimizado renderizando a string em 3 tamanhos (integração 013+, fora do spike) | depende de integração no cliente (não do spike) |
| 007-5 | Sonda variável/TTC (1 `.ttf` variável + 1 collection como asset único) | NAO-CRIADO | nenhum arquivo variável/TTC em `assets/fonts/` (todos instanciados estáticos); relatório 007 §1/§7 marca variável/TTC/fallback = **[NV]** e aprova só estáticos | nenhum (decisão já tomada: estáticos) | opcional: sonda descartável só se uma família variável for candidata real | decisão atual dispensa (estáticos completos por peso) |
| 007-6 | Registro de features ligadas (`ImageFormat` que respondem no binário de teste) | NAO-CRIADO | nenhuma bancada de textura executada; só declarações docs.rs no briefing §4; `crates/cliente/Cargo.toml` segue `bevy = "=0.20.1"` features `3d/ui` sem registro novo | 007-2 | listar formatos respondidos no binário da bancada de 007-2 | arrasta 007-2 |
| 008-1 | `favicon.ico` multi-imagem 16/32/48 | CRIADO-EMBARCADO | `assets/core/ui/favicon/favicon.ico` presente; PIL hoje: entradas `{(16,16),(32,32),(48,48)}` | 002-2 | nenhuma (exceto 003-2) | nenhum |
| 008-2 | `favicon.svg` (`sizes="any"` no HTML) | CRIADO-EMBARCADO | `assets/core/ui/favicon/favicon.svg` presente (variante pequena sobre grafite #23272B) | 002-2 | nenhuma (exceto 003-2; o `sizes=any` mora no HTML 008-10) | nenhum |
| 008-3 | `favicon-48x48.png` (PNG ≥48 p/ busca Google) | NAO-CRIADO | `assets/core/ui/favicon/` tem `favicon-32x32.png`, **não** há `favicon-48x48.png` (find/grep = 0) | 002-2 | exportar 48×48 do mestre (1 linha no gerador) | nenhum técnico |
| 008-4 | `apple-touch-icon.png` 180×180 (raiz do site, sem `sizes`) | CRIADO-EMBARCADO | `assets/core/ui/favicon/apple-touch-icon.png` presente (PIL hoje: 180×180); caminho é `assets/core/ui/favicon/`, não raiz de site (publicação é faixa 240–254) | 002-1 | nenhuma p/ o arquivo (exceto 003-2) | nenhum |
| 008-5 | `apple-touch-icon-167x167.png` | NAO-CRIADO | ausente em `assets/core/ui/favicon/` (só o 180 existe) | 002-1 | exportar 167×167 do selo | nenhum técnico |
| 008-6 | `apple-touch-icon-152x152.png` | NAO-CRIADO | ausente em `assets/core/ui/favicon/` | 002-1 | exportar 152×152 do selo | nenhum técnico |
| 008-7 | `icon-192x192.png` (`purpose: any`, manifesto) | CRIADO-EMBARCADO | presente como `assets/core/ui/favicon/icon-192.png` (192×192, nome sem sufixo de tamanho); declarado em `site.webmanifest` | 002-1 | nenhuma (exceto 003-2) | nenhum |
| 008-8 | `icon-512x512.png` (`purpose: any`) | CRIADO-EMBARCADO | presente como `assets/core/ui/favicon/icon-512.png` (512×512); declarado no webmanifest | 002-1 | nenhuma (exceto 003-2) | nenhum |
| 008-9 | `icon-maskable-512x512.png` (`purpose: maskable`, conteúdo nos 80% internos) | CRIADO-EMBARCADO | `assets/core/ui/favicon/icon-maskable-512.png` (512×512) presente; gerador usa selo a 80% (`produzir_favicon_app.py` `selo(512, 0.80)`) e declara `maskable` no webmanifest | 002-1 | nenhuma (exceto 003-2) | nenhum |
| 008-10 | Bloco HTML de ligação (`<link rel=icon/apple-touch-icon/manifest>`) como texto | NAO-CRIADO | grep `rel="icon"`/apple-touch/manifest em `assets/ tools/ docs/brand docs/governance/` = 0 hits; nenhum `.html` com o bloco | 008-1..008-9 | escrever bloco texto (site real é 240–254; o bloco é entregável deste ID) | nenhum técnico |
| 008-10b | `site.webmanifest` (ícones 192/512/maskable) | CRIADO-EMBARCADO | `assets/core/ui/favicon/site.webmanifest` presente com `icons` 192/512/maskable-512 (`src/sizes/type/purpose`) | 008-7..008-9 | nenhuma (exceto 003-2) | nenhum |
| 009-1 | `icone-app-mestre.png` (quadrado opaco; 1024 só se Apple, senão 512) | CRIADO-EMBARCADO | equivalente presente como `assets/core/ui/app/icon-app-512.png` (512×512 opaco, mínimos conferidos por PIL) + `icon-app-1024.png`; nome literal `icone-app-mestre.png` ausente | 002-1; token fundo 001 | nenhuma (exceto 003-2) | nenhum |
| 009-2 | `icone-janela-512.png` (fonte única do ícone de janela) | CRIADO-EMBARCADO | mesmo `assets/core/ui/app/icon-app-512.png` serve de fonte (512×512); relatório 009 declara `alpha=255` nos cantos medido | 002-1 | nenhuma (exceto 003-2; integração é 009-6) | nenhum p/ o PNG |
| 009-3 | `icone-app-apple-1024.png` (condicional Apple) | CRIADO-EMBARCADO | `assets/core/ui/app/icon-app-1024.png` (1024×1024) presente e criado apesar do condicional (alvo Apple segue indecidido) | 002-1 | nenhuma (exceto 003-2) | nenhum |
| 009-4 | `icone-janela-256.png` (tamanho de exibição barra/dock) | NAO-CRIADO | find `*256*` em `assets/core/ui/app/` = 0 PNG avulso (o 256 só existe como entrada dentro de `icon-app.ico`) | 002-1 | exportar 256×256 do selo | nenhum técnico |
| 009-5 | Registro do mecanismo de janela (texto manifesto/QA, item 5 do §3) | FORA-DO-PACOTE | `tools/originals/marca/009-icone-janela-relatorio.md` presente (Window 0.20.1 sem campo de ícone = provado **[EV]**; winit `set_window_icon` existe; caminho Bevy→winit = **[NV]**); não está em `docs/governance/` nem no manifesto | 002 | promover o texto a `docs/governance/` ou no manifesto via 003-2 | nenhum técnico |
| 009-6 | **Integração ícone-janela** (mecanismo aplicado em código/empacotamento) | BLOQUEADO | grep `-i icon` em `crates/cliente/src/` + `Cargo.toml` = 0 hits; nenhum `.desktop` no repo; `bevy_window::Window` 0.20.1 não tem campo de ícone **[EV docs.rs no relatório 009]** e Wayland não suporta ícone runtime **[EV winit no relatório]** | 009-5; spike em ID de implementação próprio | spike winit (`set_window_icon` 0.30.13 pinada) em branch temporária; fallback = ícone só via empacotamento (`.desktop`/atalho, 240–254) | caminho Bevy→janela winit **[NV]**; Wayland sem suporte runtime |
| 009-7 | Captura em SO real (barra/dock + alternador; normal e `--minimizado`) | NAO-CRIADO | nenhuma captura/PNG de desktop em `tools/originals/marca/` nem `docs/` (só o relatório textual 009-5) | 009-6 | executar janela minimizada e normal em SO real e anexar capturas ao QA | arrasta 009-6 |
| 009-8 | _(extra fora da lista fechada)_ `icon-app.ico` / `icon-app.icns` | CRIADO-EMBARCADO | `assets/core/ui/app/icon-app.ico` (entradas PIL 16–256) e `icon-app.icns` presentes, gerados via PIL; briefing §3 mandava **não** entregar `.ico/.icns` sem fonte oficial lida — validade macOS do `.icns` segue **[NV]** no relatório 009 | 009-3 | validar `.icns` em macOS real ou remover se a faixa 240–254 trouxer fontes próprias | `.icns` não validado em macOS |

## Spikes 004–006 (+ perna textura do 007): o que existe hoje × o que falta p/ veredito final

### 004 — glTF/animação/rig (`tools/spike-gltf/`, relatório em `docs/governance/spikes/004-spike-gltf-rig.md`)

- **Existe**: scaffold standalone pinado (`=0.20.1`), `gen_boneco.py` (trimesh/pygltflib),
  `boneco-teste.glb` nos 3 clipes de nó (quiz: 372 tris), `validator-report.json`
  (Khronos 2.0.0-dev.3.10, 0 erros/0 warnings — o binário segue em
  `/tmp/opencode/validator/gltf_validator`, fora do versionamento e fora do `PATH`),
  código de bancada headless (230 linhas), matriz de 8 extensões confirmada na fonte pinada.
- **Falta p/ veredito**: (1) saída literal de `cargo check` + run headless provando
  `Scene(0)`/`Animation(i)`/blend (hoje `PENDENTE-DE-EXECUÇÃO`, sem `target/` nem log);
  (2) rig skinned ≥15 ossos + evento `hit_teste` no frame de contato (exige Blender
  ou GLB skinned manual); (3) GLBs negativos (Draco/meshopt) reproduzindo rejeição;
  (4) tempo de carga a frio e FPS com 10+40 entidades. Sem (1)–(2), 030–035 só estão
  destravados na perna "carga de cena/clipe", não na esquelética.

### 005 — Partículas Hanabi × CPU (`tools/spike-hanabi/`, relatório em `docs/governance/spikes/005-spike-particulas-hanabi.md`)

- **Existe**: scaffold com `bevy_hanabi = "=0.20.0"` ao lado do pin `=0.20.1`,
  emissor GPU de aerossol em código + RON derivado do exemplo oficial (4 literais
  alterados, conferido com `cmp`), `gas-aerossol.params.json`, `radial.png` 64×64,
  atrito `anyhow` documentado com fonte **[EV]**.
- **Falta p/ veredito**: (1) log literal do `cargo check` contra o pin (binário
  passa/reprova — hoje pendente, sem `target/`); (2) run visual ou headless do aerossol
  com screenshot a ~8 m e medição de tempo de frame GPU×CPU; (3) **emissor CPU de
  folhas `Mesh3d` inteiro** (33–60 folhas, pouso em 3 amostras) — sem ele a tabela
  GPU/CPU/híbrido por efeito não fecha; (4) decisão sobre `anyhow` transitivo e sobre
  o build falho do docs.rs 0.20.0 (ver §Web: continua falho hoje).

### 006 — Captura de frames/vídeo (`tools/spike-captura/`, relatório em `docs/governance/spikes/006-spike-captura-video.md`)

- **Existe**: scaffold pinado + código headless (render target 1920×1080, câmera
  orbital por `FrameCount`, pump+`poll(Wait)`, `Screenshot::image`+`save_to_disk`
  conferidos na fonte 0.20.1 local); ffmpeg presente na máquina.
- **Falta p/ veredito**: (1) **qualquer** run (`cargo check`/`cargo run` pendentes;
  nenhum `frame*.png`, log ou `target/` no disco); (2) sequência ≥300 frames 1080p30
  com contagem/hash e 2º take p/ determinismo ≥99%; (3) MP4 de prova + `ffprobe`;
  (4) tabela de custo ms/frame/GB e comportamento com `--minimizado`; (5) caminho de
  janela (só se headless falhar) e decisão `EasyScreenshotPlugin/screenrecording` ×
  PNG+FFmpeg externo. O código fixa `FRAMES=5`; os 300 frames são parâmetro de run, não código novo.

### 007 (perna textura/KTX2) — não é spike 004–006, mas é o maior buraco do bloco

- **Existe (fonte)**: loader `.ttf/.otf` **[EV docs.rs]**, 12 TTFs locais auditados
  por cmap (pt-BR/DE completos; setas faltam em 9/12), veredito "estáticos por peso".
- **Falta (textura)**: cubo-teste com PNG diff/nor/rough embutido, prova normal-GL,
  tile 3×3/sampler-repeat, encoder KTX2 + tabela PNG×KTX2 (bytes/tempo), registro de
  `ImageFormat`. Nada disso foi executado; o relatório `007-spike-fontes-parcial.md`
  declara a perna `[NV]` no cabeçalho. Fallback já decidido em ambos os briefings:
  PNG embutido no GLB (hoje a única via provada por declaração, não por bancada).

## Web — caminho de produção atual dos itens faltantes (fontes primárias)

Busca web retornou HTTP 429 nesta auditoria; a confirmação abaixo é por fetch direto
nas páginas oficiais (URLs visitadas em 12/12/2026). **[EV]** = visto na página;
**[NV]** = página não confirmou (anotado onde ocorreu).

- **Blender continua ausente local, mas tem caminho oficial ativo** — `command -v
  blender` = AUSENTE nesta máquina **[EV local hoje]**. A árvore oficial lista
  releases até `Blender5.3/` (08-Dec-2026) **[EV](https://download.blender.org/release/)**;
  a página `blender.org/download/` retornou 403 ao fetch = **[NV]** por esta via.
  Próximo passo viável p/ 004-2/007-2: instalar da árvore oficial (ou pacote do SO) e
  fotografar a caixa de diálogo do exportador glTF real (opções seguem **[NV]** até lá,
  como já marcavam 003/004).
- **Inkscape continua ausente local, com release oficial vigente** — `command -v
  inkscape` = AUSENTE **[EV local hoje]**. Página oficial anuncia **Inkscape 1.4.4**
  (released May 6, 2026) com download GNU/Linux **[EV](https://inkscape.org/release/)**,
  inclusive em pt-BR/FR/DE/ES na mesma página. Caminho p/ 002-1 (autoria), 002-7/8
  (contornos) e exports 008/009.
- **glTF-Validator disponível** — releases oficiais no GitHub, topo `v2.0.0-dev.3.10`
  (pré-release, 22 Oct, pacotes pré-compilados) **[EV](https://github.com/KhronosGroup/glTF-Validator/releases)**;
  é exatamente a versão do relatório já arquivado do 004 (0 erros). Ou seja: a
  ferramenta **não** é bloqueador — basta versionar/baixar o binário em vez de depender
  de `/tmp/opencode/validator/`.
- **Hanabi disponível em crates.io, mas docs.rs da 0.20.0 segue falho** — página do
  crate: `bevy_hanabi 0.20.0` (2026-11-01), dependências `anyhow ^1.0`, `wgpu ^30`,
  `bevy ^0.20`, licença MIT OR Apache-2.0, e o aviso literal "docs.rs failed to build
  bevy_hanabi-0.20.0" (último build bom = 0.19.0) **[EV](https://docs.rs/crate/bevy_hanabi/latest)**.
  Confirma o risco do briefing 005: disponibilidade ≠ compilação provada no pin —
  o `cargo check` (005-4) continua sendo o teste decisivo.
- **KTX2 tem encoder oficial ativo (fecha o [NV] do 007)** — KTX-Software Khronos:
  `v4.4.2` marcada **Latest** e `v5.0.0-rc2` (pré-release) com tabela de migração
  `toktx → ktx create` (ferramentas legadas removidas na v5) **[EV](https://github.com/KhronosGroup/KTX-Software/releases)**.
  Localmente `toktx`/`basisu` seguem AUSENTES **[EV local hoje]** — o bloqueador de
  007-3 é instalação local, não inexistência do encoder.
- **Ícone de janela (009-6)** — sem fetch novo: o relatório local 009 já é **[EV]**
  com URL (`bevy_window 0.20.1` sem campo de ícone; winit 0.30.13 com
  `set_window_icon`, Windows/X11 apenas). Nenhuma fonte nova foi buscada além do necessário.

## Top bloqueadores

1. **Manifesto real não mesclado (003-2)** — `assets/manifest.json` com 1 entrada;
   validador reprova hoje com **165 órfãos** (toda a produção 001–009 embarcada está
   fora do manifesto). Fragmentos somam 304 entradas em `tools/` com schemas
   divergentes. Enquanto não mesclar + recalcar `sha256_conteudo`, o pacote é
   fail-closed reprovado — é o bloqueador nº 1 de tudo que já foi criado.
2. **Builds/runs dos spikes nunca executados (004-4b, 005-4, 006-2)** — código e
   relatórios existem; **zero** `target/`, log de `cargo check/run`, frame PNG ou
   MP4 nos três spikes. Sem run arquivado, nenhum veredito binário §8 pode ser assinado.
3. **Blender/Inkscape ausentes (004-2, 002-7/8)** — sem Blender não há skin/rig
   (004 esquelético + 030–035 pendentes) e sem Inkscape não há contornos manuais dos
   lockups. Ambos têm release oficial vigente (§Web); é instalação, não pesquisa.
4. **Lockups provisórios (002-7, 002-8, arrasta 002-9/002-10)** — SVG com `<text>`
   Oswald/Noto fallback e PNG com Noto de sistema; Ê e desenho travam até converter
   em contornos da Oswald já vendorizada.
5. **Pernas não montadas: CPU folhas do 005 (005-3) e textura/KTX2 do 007
   (007-2/3/6)** — não são bloqueios de ferramenta (encoder KTX existe **[EV]**),
   são bancadas não executadas; o fallback PNG-embutido segue sem prova de normal/tile.
6. **Integração ícone-janela (009-6/009-7)** — `Window` 0.20.1 sem campo de ícone
   **[EV]**, caminho Bevy→winit **[NV]**, Wayland sem suporte runtime **[EV]**,
   zero código em `crates/cliente/` e zero captura em SO real. Os PNGs 512/1024
   existem; o gesto de aplicá-los, não.
7. **Faltas pequenas de export (008-3/5/6/10, 009-4)** — favicon 48px, touch
   167/152, bloco HTML e janela-256: todos deriváveis do mestre existente com o
   gerador atual, sem desenho novo. Baratos, mas hoje são linhas NAO-CRIADO reais.

## Nota de escopo

Esta auditoria cobre só os briefings 001–009. Divergências de caminho encontradas
(fora vs. dentro do pacote, nomes `icon-192.png` vs. `icon-192x192.png`, relatórios
de spike em `docs/governance/spikes/` em vez de `docs/research/`, `.ico/.icns` do
009 entregues além da lista fechada) foram registradas como evidência de cada
linha, sem reescrever briefing nem manifesto. Arquivos irmãos desta série:
`assets/not-created/120-131__*.md`, `170-189__*.md`, `240-257__*.md`.
