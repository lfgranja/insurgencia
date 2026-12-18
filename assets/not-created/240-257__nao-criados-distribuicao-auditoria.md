# 240–257 — Auditoria de assets NÃO criados (distribuição)

Data da auditoria: 2026-12-12. Escopo: briefings `240–257` em
`docs/research/briefings-assets-2026-12-12/`. Nenhum asset derivado foi criado
nesta auditoria; o único arquivo novo é este relatório.

## Resumo

- **18 IDs auditados (240–257): 14 BLOQUEADO, 3 PARCIAL, 1 NAO-CRIADO, 0 CRIADO.**
- Derivados Steam/press-kit/OG/social/badge em `assets/`, `docs/` ou `tools/`:
  **nenhum arquivo de asset** — os únicos matches do inventário são os próprios
  briefings (e um doc antigo de GTM), não entregáveis.
- Insumos **002 (marca) e 008 (favicon) existem em disco** em
  `assets/core/ui/marca/` e `assets/core/ui/favicon/`, mas estão **não
  rastreados (`git status --short` = `??`)** — presentes no worktree, não
  mesclados. Não foram contados como derivados 240+.
- Insumos críticos **183 (key art hero) e 220 (capturas-mestras) estão ausentes**
  (0 arquivos); **188 (masters sociais OG/GitHub)** também ausente. Isso bloqueia
  o entregável completo de 240–251 e 254–255.
- `assets/manifest.json` existe, porém **não mesclado, com 1 entrada** e
  `sha256_conteudo` divergente. Validador executado agora (ver §Validador):
  `REPROVADO (entradas=1 erros=165)`, exit 1 — 164 arquivos embarcados órfãos.
- `COPYRIGHT.txt:14` **ainda está errado** (257): afirma que não há assets de
  terceiros versionados, embora haja fontes OFL e prompts Kenney em disco.

### Critérios de classificação

| Status | Critério usado nesta auditoria |
|---|---|
| `BLOQUEADO` | Entregável completo impossível sem insumo crítico ausente (183, 220, 188, 240 ou manifesto mesclado), mesmo com 002 presente em disco. |
| `PARCIAL` | Subconjunto real já existe em disco/dado reutilizável (favicon do 008 para o 252, dados de CI para o 253, snapshots em `LICENSES/` para o 256), mas o entregável do briefing está incompleto. |
| `NAO-CRIADO` | Nenhum output do entregável existe e a correção/criação já é executável sem o bloqueio impeditivo (caso do parágrafo corretivo do 257). |
| `CRIADO` | Nenhum ID 240–257 atingiu este status. |

## Método e evidência reproduzível

```bash
# inventário pedido (versão com parênteses para não perder matches do 1º -o)
find assets docs tools \( -iname '*steam*' -o -iname '*capsula*' -o -iname '*presskit*' \
  -o -iname '*press-kit*' -o -iname '*og-*' -o -iname '*social-preview*' -o -iname '*badge*' \)

ls -l assets/manifest.json
python3 scripts/ci/check_asset_manifest.py   # saída integral no apêndice
LC_ALL=C sed -n '14p' COPYRIGHT.txt
git status --short -- assets/manifest.json assets/LICENSES assets/core/ui/marca assets/core/ui/favicon
```

Resultado do inventário (excluindo briefings):

```text
docs/research/briefings-assets-2026-12-12/188__masters-sociais-og-github.md
docs/research/briefings-assets-2026-12-12/232__clips-devlog-feature.md
docs/research/briefings-assets-2026-12-12/241__steam-capsulas-loja.md
docs/research/briefings-assets-2026-12-12/242__steam-biblioteca-assets.md
docs/research/briefings-assets-2026-12-12/243__steam-eventos-overrides.md
docs/research/briefings-assets-2026-12-12/250__press-kit-completo.md
docs/research/briefings-assets-2026-12-12/252__site-og-diagramas-docs.md
docs/research/briefings-assets-2026-12-12/253__badges-build-visuais.md
docs/research/slotbound-2026-11-21-steam-gtm.md
```

Ou seja: 9 matches de **nome de briefing/doc**, 0 arquivos em `assets/` ou
`tools/` com cápsula Steam, press-kit, OG, social-preview ou badge. Buscas
complementares sem nenhum entregável: `*key-art*`, `*captura*`/`*screenshot*`
(só spikes/docs), `*itch*`, `*discord*`, `*youtube*`, `*twitch*`, `*telegram*`,
`*diagramas*`, `docs/checklist-publicacao-assets.md`,
`scripts/check_assets_dims.py`, diretório `site/` — todos ausentes.
`tools/spike-captura/` é um spike de código (Cargo + `src/main.rs`), não a
biblioteca-mestra 220.

Sem busca web nova: nenhuma dimensão dos briefings divergiu dos arquivos
locais a ponto de exigir revalidação; dimensões `[EV]` são citadas como no
briefing e itens já marcados `[NV]` permanecem `[NV]` (não promovidos).

### Estado dos insumos

| Insumo | Existe? | Evidência |
|---|---|---|
| 002 marca/lockups | Sim, em disco, não mesclado | `assets/core/ui/marca/`: 18 arquivos (3 lockups × cor/mono-branco/mono-preto em SVG+PNG + símbolo idem); `git status` = `?? assets/core/ui/marca/` |
| 008 favicon | Sim, em disco, não mesclado | `assets/core/ui/favicon/`: `favicon.ico`, `favicon.svg`, `favicon-32x32.png`, `apple-touch-icon.png`, `icon-192.png`, `icon-512.png`, `icon-maskable-512.png`, `site.webmanifest`; `?? assets/core/ui/favicon/` |
| 183 key art hero | **Não** | 0 arquivos `*key-art*`/`*hero*` em `assets/docs/tools` (só o briefing 183); cessão FOSS inexistente |
| 188 masters sociais | **Não** | 0 OG/preview; só o briefing 188 |
| 220 capturas-mestras | **Não** | 0 `screenshots-mestres/shot-*`; só spikes (`tools/spike-captura`, docs de spike 006) |
| Manifesto (003) | Sim, não mesclado, incompleto | `assets/manifest.json` (1 entrada: `fonte-noto-sans-regular`, `assets/fonts/NotoSans-Regular.ttf`); `?? assets/manifest.json`; sha divergente no validador |
| Licenças snapshotadas | Sim, não mesclado | `assets/LICENSES/{OFL-1.1,CC0-1.0,CC-BY-4.0,MIT}.txt` (4 textos, 12/12 08:44) + `OFL.txt` por família em `assets/fonts/*/`;
 `?? assets/LICENSES/` |

## Tabela 240–257

| ID | entregável | status | evidência | depende | próximo passo | bloqueador |
|---|---|---|---|---|---|---|
| 240 | Masters de distribuição: logos SVG+PNG 2048, `simbolo-512/32`, `key-art-limpa-3840` + hero `3840x1240`, `screenshots-mestres/shot-01..08` + `rotulos.json`, `fact-sheet-fonte.md` | BLOQUEADO | 0 masters; 002 existe em `assets/core/ui/marca/` (18 arq.), 183 e 220 ausentes; manifesto 1 entrada não mesclado | 002, 183, 220 | Criar 183 e 220; mesclar manifesto das entradas 002; só então compor/exportar masters | 183 ausente; 220 ausente; manifesto não mesclado |
| 241 | Steam loja: header `920x430`, small `462x174`, main `1232x706`, vertical `748x896`, bg `1438x810`, screenshots ≥5 `≥1920x1080` [EV briefing] | BLOQUEADO | 0 cápsulas/shots Steam (inventário só acha o briefing 241); sem 240/183/220/188 | 002, 183, 188, 220, 240 | Após 240: compor 4 cápsulas + bg e exportar shots de 220 rotulados; não publicar placeholder | 183, 220, 240 (e 188) ausentes |
| 242 | Steam biblioteca: lib-capsule `600x900`, lib-header `920x430`, lib-hero `3840x1240` sem texto (safe `860x380`), lib-logo `1280` transparente, shortcut `512`+`.ico`, appicon `184x184` (+macicon `[NV]` painel) | BLOQUEADO | 0 arquivos Steam; hero exige key art limpa de 183/240 | 002, 183, 240 | Após 183/240: recortar hero na zona segura e exportar logo/ícones de 002 | 183 ausente; 240 ausente; macicon `[NV]` |
| 243 | Steam eventos/overrides: event-cover `800x450`, event-header `1920x622`, templates override por cápsula (≤14 dias), exemplo major-update PT/EN, `steam-eventos-cadastro.md` | BLOQUEADO | 0 arquivos de evento/override; templates pressupõem cápsulas-base do 241 | 002, 183, 220, 240, 241 | Após 241: montar templates com camadas arte/logo/texto e cadastro por evento | 241 ausente (encadeia 183/220/240) |
| 244 | itch.io: cover `630x500` (315:250), screenshots 3–5, `itch-trailer-embed.md` (suporte embed `[NV]` painel) | BLOQUEADO | 0 capa/shots/embed itch; só briefing 244 | 002, 183, 220, 240 (+ trailer 247 p/ embed) | Após 240/247: compor capa de 183+002, copiar shots rotulados de 220 | 183, 220, 240 ausentes; trailer 247 ausente |
| 245 | GitHub: social-preview `1280x640` <1 MB [EV], avatar `500x500` alvo (`[NV]` oficial), readme-hero ≤10 MB alvo (`[NV]`) | BLOQUEADO | 0 preview/avatar/hero; sem `README.md` na raiz; repo sem social preview configurado (briefing) | 002, 183, 188, 240 | Após 188/240: compor preview 1280×640 de 183+002, avatar do símbolo 240 | 183, 188, 240 ausentes; avatar/hero `[NV]` |
| 246 | Discord: icon `512x512` alvo (`[NV]`), banner `1920x1080` (≥`960x540`, topo 48 px [EV]), invite `1920x1080` alvo (`[NV]`) | BLOQUEADO | 0 arquivos Discord; servidor público `[NV]` no briefing | 002, 183, 240 | Após 240 e decisão de abrir servidor: exportar ícone/banner/invite; revalidar px no painel | 183, 240 ausentes; servidor/painel `[NV]` |
| 247 | YouTube: banner `2560x1440` zona `1235x338` (`[NV]`), avatar `800x800` (`[NV]`), thumbs, Shorts `2160x3840` (`[NV]`), trailer-master `mp4`+`.vtt` (229–239) | BLOQUEADO | 0 arquivos YouTube/trailer/Shorts; canal público `[NV]` | 002, 183, 188, 220–239, 240 | Após 220–239/240: banner/avatar/thumbs de gameplay real; revalidar dims no Studio | 183, 220–239, 240 ausentes; dims oficiais `[NV]` (doc retornou 404 na verificação do briefing) |
| 248 | Twitch: profile `256x256`, banner `1200x480`, offline `1920x1080`, painéis 01–04 — todos px `[NV]` painel | BLOQUEADO | 0 arquivos Twitch; canal `[NV]` | 002, 183, 240 (+ overlays 220–239/160–166) | Após 240: derivados de símbolo/key art; revalidar px no painel | 183, 240 ausentes; dimensões `[NV]` |
| 249 | Telegram: foto `800x800` (recomendado [EV] `core.telegram.org/api/files`), post-modelo `1280`, post sem texto, sticker-pack opcional (`[NV]` post/mínimo) | BLOQUEADO | 0 arquivos Telegram; canal `[NV]` | 002, 183, 220, 240 | Após 240: foto do símbolo com margem p/ corte circular; posts com legenda-texto | 183, 220, 240 ausentes; canal/post `[NV]` |
| 250 | Press kit: fact-sheet PDF+PNG, `logo/`, `key-art/` + hero `3840x1240`, screenshots 8+ e `credits.txt`, `index.html` via `presskit.html` MIT [EV], `presskit.zip` + fonte `.md` (preço/data/plataformas `[NV]`) | BLOQUEADO | 0 `presskit*`/`fact-sheet*` em disco (só briefing 250); template MIT não baixado/versionado | 002, 183, 220, 240, 242 | Após 242: montar pacote/zips a partir de 240; escrever “a anunciar” onde `[NV]` | 183, 220, 240, 242 ausentes |
| 251 | Ligas/servidores: cartaz A4 (SVG+PDF+`2480` PNG), certificado, one-pager PT/EN, post-resultado + imagem `1920x1080` (data/premiação/como-entrar `[NV]`; sem rede/lobby real) | BLOQUEADO | 0 materiais de liga; nenhum canal 243/246/249 criado | 002, 183, 240, 243, 246, 249 | Após 240: montar mestres SVG com texto vivo; dados de edição ficam `[NV]` até haver liga/rede | 183, 240 e canais ausentes; rede/liga inexistente |
| 252 | Site/OG: `og-1200x630` JPG+PNG + tags `og:image*`, favicon.ico/svg + touch `180` + android `192/512` + `site.webmanifest`, diagramas SVG+PNG ~`2400` dark/light | PARCIAL | Favicon do 008 **existe** em `assets/core/ui/favicon/` (8 arq., incl. ico/svg/180/192/512/manifest) mas **não** há `site/`, OG, tags nem diagramas; 0 `*og-*` em assets | 002, 008, 183, 188, 240 | Mover/copiar favicon 008 p/ `site/` + tags quando houver site; OG/diagramas só após 183/240 | OG/diagramas bloqueados por 183/240; caminho `site/` ausente |
| 253 | Badges: `readme/badges.md`, `readme/badges-estaticos/*.svg`, `readme/badge-notas.md` (CI/licença/versão/testes com fonte+data) | PARCIAL | Dados existem (`verify.sh`, CI, `LICENSE`, `Cargo.toml`, símbolo 002 em disco) — estado “parcial” já no briefing; mas 0 badges e **sem `README.md` na raiz** p/ recebê-los; endpoint shields/GitHub `[NV]` | 002, 240; dados reais do repo | Montar bloco Markdown + SVGs estáticos lendo fatos do repo na data; registrar fonte/data em `badge-notas.md` | Entregáveis ausentes; serviço de badge `[NV]` antes de adotar terceiro |
| 254 | Checklist de publicação: `docs/checklist-publicacao-assets.md`, `scripts/check_assets_dims.py`, `docs/evidencias/publicacao-AAAA-MM-DD/` | BLOQUEADO | Os 3 artefatos ausentes (verificado por `ls`/`find`); checklist referencia 240–253, todos não criados/parciais | 240–253 | Após 240–253: escrever checklist por canal + script de dims fail-closed; snapshots só na publicação | Depende de tudo (240–253); nenhum canal publicável hoje |
| 255 | Auditoria final do pacote: relatório datado em `docs/governance/`, saída bruta do validador, relatórios glTF-Validator, lista de NCs, termo de liberação com `sha256_conteudo` final | BLOQUEADO | Sem pacote auditável: manifesto 1 entrada **não mesclado** (`??`), validador **REPROVADO 165 erros** (164 órfãos + sha), 257 não corrigido; briefing: “auditoria sobre conjunto vazio reprova por vacuidade” | 003, 004–007, 257 + inventário 010–239 | Mesclar/corrigir manifesto (003) e fechar 010–239 + 257; reexecutar validador até exit 0 e só então auditar arquivo a arquivo | Manifesto não mesclado/incompleto; hash divergente; 257 pendente |
| 256 | Revisão anual de licenças/fontes: relatório anual datado, snapshots novos versionados, lista de fontes mortas/mudadas, ficha `[NV]` atualizada (ciclo 12 meses pós-255) | PARCIAL | **Incipiente**: `assets/LICENSES/{OFL-1.1,CC0-1.0,CC-BY-4.0,MIT}.txt` já snapshotados em disco (não mesclados) + `assets/fonts/*/OFL.txt`; mas sem relatório anual, sem universo do manifesto (1 entrada cobre só `NotoSans-Regular.ttf` legado) e sem ciclo iniciado | 003, 255 | Após 255/manifesto mesclado: extrair conjunto de licenças do manifesto e revalidar cada fonte primária na página do detentor | Universo licenciado indefinido (manifesto 1 entrada); 255 não ocorreu |
| 257 | Correção `COPYRIGHT.txt` + baterias: parágrafo/seção de terceiros na raiz, bateria do repo, bateria da tela Créditos, registro em changelog — tudo gerado do manifesto (003) | NAO-CRIADO | `COPYRIGHT.txt:14` hoje, verbatim: “Assets de terceiros: não há assets de terceiros versionados neste repositório.” — **ainda errado**: há OFL em `assets/fonts/**` (Anton/Noto/Oswald/Atkinson + `OFL.txt`s), `assets/fonts/NotoSans-Regular.ttf`+`docs/governance/font-provenance.md`, prompts Kenney em `assets/core/ui/prompts/kenney/` (com `LICENSE-kenney-input-prompts.txt`); nenhuma bateria gerada | 003 (gerador/formato); parágrafo corretivo já executável | Corrigir já as linhas 14–16 listando OFL/Kenney presentes + ponteiro p/ `assets/LICENSES/`; gerar baterias do manifesto quando o 003 mesclar | Não há bloqueio impeditivo p/ o parágrafo; gerador completo depende de 003 mesclado |

## Validador do manifesto — saída integral executada agora

Comando: `python3 scripts/ci/check_asset_manifest.py` — exit `1`.
Resumo: `REPROVADO (entradas=1 erros=165)` = 164 arquivos embarcados órfãos
(sem linha no manifesto) + 1 `sha256_conteudo` divergente. O manifesto declara
1 entrada (`fonte-noto-sans-regular`, OFL-1.1); todo o resto em disco —
marca/favicon/fontes novas/Kenney/UI — está órfão em relação a ele.

```text
check_asset_manifest: REPROVADO (entradas=1 erros=165)
  - assets/core/ui/app/icon-app-1024.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/app/icon-app-512.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/atlas/icones-atlas.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/atlas/ui-atlas-128.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/atlas/ui-atlas-256.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/atlas/ui-atlas-64.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/favicon/apple-touch-icon.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/favicon/favicon-32x32.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/favicon/icon-192.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/favicon/icon-512.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/favicon/icon-maskable-512.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/chip-dano.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/chip-distancia.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/chip-soltura.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/efeito-escudo.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/efeito-gas.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/efeito-silencio.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/hab-agi-e.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/hab-agi-q.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/hab-agi-r.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/hab-agi-w.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/hab-art-e.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/hab-art-q.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/hab-art-r.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/hab-art-w.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/hab-cmp-e.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/hab-cmp-q.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/hab-cmp-r.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/hab-cmp-w-alt.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/hab-cmp-w.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/hab-gue-e.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/hab-gue-q.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/hab-gue-r.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/hab-gue-w.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/hab-int-e.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/hab-int-q.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/hab-int-r.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/hab-int-w.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/hab-mer-e.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/hab-mer-q.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/hab-mer-r.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/hab-mer-w.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/ilha-ativo.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/ilha-bloqueada.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/ilha-central.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/ilha-contestado.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/ilha-convertido.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/ilha-latente.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/ilha-preparado.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/ilha-reconvertido.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/item-alavanca.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/item-bandagem.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/item-bigorna.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/item-capacete.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/item-racao.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/marc-alavanca.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/marc-aliado.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/marc-coleta.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/marc-inimigo.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/marc-objetivo.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/marc-oficina.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/marc-placa.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/marc-ponte.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/rec-equipe.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/rec-folego.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/rec-materiais.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/rec-ouro.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/rec-suprimentos.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/rec-tempo.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/rec-vida.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/rec-xp.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/sinc-falha.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/sinc-pendente.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/icones/sinc-pronta.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/marca/lockup-empilhado-cor.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/marca/lockup-empilhado-mono-branco.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/marca/lockup-empilhado-mono-preto.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/marca/lockup-horizontal-cor.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/marca/lockup-horizontal-mono-branco.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/marca/lockup-horizontal-mono-preto.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/marca/marca-simbolo-cor.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/marca/marca-simbolo-mono-branco.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/marca/marca-simbolo-mono-preto.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/paineis/barra-canalizacao-cheia.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/paineis/barra-canalizacao-vazia.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/paineis/barra-canalizacao.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/paineis/barra-rachadura.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/paineis/botao-destrutivo-desabilitado.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/paineis/botao-destrutivo-foco.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/paineis/botao-destrutivo-hover.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/paineis/botao-destrutivo-normal.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/paineis/botao-destrutivo-pressionado.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/paineis/botao-primario-desabilitado.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/paineis/botao-primario-foco.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/paineis/botao-primario-hover.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/paineis/botao-primario-normal.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/paineis/botao-primario-pressionado.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/paineis/botao-secundario-desabilitado.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/paineis/botao-secundario-foco.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/paineis/botao-secundario-hover.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/paineis/botao-secundario-normal.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/paineis/botao-secundario-pressionado.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/paineis/fundo-modal.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/paineis/legenda-60.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/paineis/legenda-opaco.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/paineis/legenda-transparente.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/paineis/painel-alerta.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/paineis/painel-recursos.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/paineis/painel.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/paineis/slot-qwer.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/paineis/slot-ult.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/prompts/kenney/generico/kenney-generic_button_circle_fill.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/prompts/kenney/generico/kenney-generic_button_circle_outline.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/prompts/kenney/generico/kenney-generic_button_finger.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/prompts/kenney/generico/kenney-generic_button_finger_pressed.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/prompts/kenney/generico/kenney-generic_button_trigger_a.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/prompts/kenney/generico/kenney-generic_button_trigger_b.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/prompts/kenney/playstation/kenney-playstation_button_circle.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/prompts/kenney/playstation/kenney-playstation_button_cross.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/prompts/kenney/playstation/kenney-playstation_button_square.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/prompts/kenney/playstation/kenney-playstation_button_triangle.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/prompts/kenney/playstation/kenney-playstation_dpad_down.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/prompts/kenney/playstation/kenney-playstation_dpad_left.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/prompts/kenney/playstation/kenney-playstation_dpad_right.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/prompts/kenney/playstation/kenney-playstation_dpad_up.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/prompts/kenney/playstation/kenney-playstation_trigger_l1.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/prompts/kenney/playstation/kenney-playstation_trigger_l2.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/prompts/kenney/playstation/kenney-playstation_trigger_r1.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/prompts/kenney/playstation/kenney-playstation_trigger_r2.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/prompts/kenney/teclado/kenney-keyboard_arrow_down.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/prompts/kenney/teclado/kenney-keyboard_arrow_left.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/prompts/kenney/teclado/kenney-keyboard_arrow_right.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/prompts/kenney/teclado/kenney-keyboard_arrow_up.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/prompts/kenney/teclado/kenney-keyboard_enter.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/prompts/kenney/teclado/kenney-keyboard_escape.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/prompts/kenney/teclado/kenney-keyboard_outline.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/prompts/kenney/teclado/kenney-keyboard_space.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/prompts/kenney/teclado/kenney-mouse.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/prompts/kenney/teclado/kenney-mouse_left.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/prompts/kenney/teclado/kenney-mouse_right.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/prompts/kenney/xbox/kenney-xbox_button_a.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/prompts/kenney/xbox/kenney-xbox_button_b.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/prompts/kenney/xbox/kenney-xbox_button_x.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/prompts/kenney/xbox/kenney-xbox_button_y.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/prompts/kenney/xbox/kenney-xbox_dpad_down.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/prompts/kenney/xbox/kenney-xbox_dpad_left.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/prompts/kenney/xbox/kenney-xbox_dpad_right.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/prompts/kenney/xbox/kenney-xbox_dpad_up.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/prompts/kenney/xbox/kenney-xbox_lb.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/prompts/kenney/xbox/kenney-xbox_lt.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/prompts/kenney/xbox/kenney-xbox_rb.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/core/ui/prompts/kenney/xbox/kenney-xbox_rt.png: arquivo embarcado órfão (sem linha no manifesto)
  - assets/fonts/anton/Anton-Regular.ttf: arquivo embarcado órfão (sem linha no manifesto)
  - assets/fonts/atkinson-hyperlegible-next/AtkinsonHyperlegibleNext-Bold.ttf: arquivo embarcado órfão (sem linha no manifesto)
  - assets/fonts/atkinson-hyperlegible-next/AtkinsonHyperlegibleNext-Regular.ttf: arquivo embarcado órfão (sem linha no manifesto)
  - assets/fonts/noto-sans/NotoSans-Bold.ttf: arquivo embarcado órfão (sem linha no manifesto)
  - assets/fonts/noto-sans/NotoSans-ExtraBold.ttf: arquivo embarcado órfão (sem linha no manifesto)
  - assets/fonts/noto-sans/NotoSans-Regular.ttf: arquivo embarcado órfão (sem linha no manifesto)
  - assets/fonts/noto-sans/NotoSans-SemiBold.ttf: arquivo embarcado órfão (sem linha no manifesto)
  - assets/fonts/noto-sans-mono/NotoSansMono-Bold.ttf: arquivo embarcado órfão (sem linha no manifesto)
  - assets/fonts/noto-sans-mono/NotoSansMono-Regular.ttf: arquivo embarcado órfão (sem linha no manifesto)
  - assets/fonts/oswald/Oswald-Bold.ttf: arquivo embarcado órfão (sem linha no manifesto)
  - assets/fonts/oswald/Oswald-Medium.ttf: arquivo embarcado órfão (sem linha no manifesto)
  - assets/fonts/oswald/Oswald-SemiBold.ttf: arquivo embarcado órfão (sem linha no manifesto)
  - manifesto: sha256_conteudo não confere (manifesto='810e8de9058ce9f5fd20f92250e5eddca911f466f9f8fed9453cbeef0d9d175d' recalculado=e3ff9ca7b1678506575c5a301ac5199aa365dd51e8531ebfd25d2df21466aebd)
EXIT:1
```

## Contagens finais

| Status | IDs | Qtd |
|---|---|---|
| BLOQUEADO | 240, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 251, 254, 255 | 14 |
| PARCIAL | 252, 253, 256 | 3 |
| NAO-CRIADO | 257 | 1 |
| CRIADO | — | 0 |
| **Total** | 240–257 | **18** |
