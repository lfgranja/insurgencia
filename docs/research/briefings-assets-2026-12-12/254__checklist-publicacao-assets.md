# 254 — Checklist de publicação de assets (pré-upload por canal)

| Campo | Valor |
|---|---|
| ID / arquivo | 254__checklist-publicacao-assets |
| Asset (pt-BR) | Checklist executável de conferência antes de publicar em cada canal |
| Categoria | distribuição (fundação) |
| Onda de criação | bloco 240–254 (§10 da síntese) |
| Prioridade | P1 |
| Depende de | 240, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 251, 252, 253 |
| Bloqueia | publicação em qualquer canal |
| Impacto no jogador | identidade/legibilidade (última barreira contra publicar errado) |
| Esforço estimado | S — documento-checklist + script de conferência de dimensões |
| Estado no repo hoje | ausente |

## 1. Objetivo e papel no jogo

Gate humano+script antes de cada upload: dimensão/formato/limite conferidos na doc
oficial do dia, licença arquivada, regra de plataforma respeitada. Publicar sem ele é o
erro caro (cápsula recusada, screenshot-texto, fato inventado).

## 2. Direção (visual/sonora/de conteúdo)

- **LOCKS:** checklist referencia IDs 240–253, nunca cópia divergente de dimensões.
- **EXCLUDES:** marcar item sem evidência; "conferido" por memória; relaxar regra p/ publicar (fail-closed, §11.2 da síntese).

## 3. Entregáveis (lista fechada)

1. `docs/checklist-publicacao-assets.md` — tabela canal × item × dimensão/fato × [EV]/[NV] × URL oficial × data.
2. `scripts/check_assets_dims.py` — confere W×H/bytes dos arquivos listados de 241–252 e sai ≠0 em divergência.
3. `docs/evidencias/publicacao-AAAA-MM-DD/` — snapshots datados das docs oficiais consultadas na publicação.

## 4. Especificações técnicas

URLs oficiais-fonte por canal (reabrir na data, não confiar na cópia):

| Canal | URL oficial [EV 12/12/2026] | Dims/limite-chave |
|---|---|---|
| Steam visão geral | https://partner.steamgames.com/doc/store/assets | ago/2024: antigos não aceitos |
| Steam loja | https://partner.steamgames.com/doc/store/assets/standard | 920×430 / 462×174 / 1232×706 / 748×896 / ≥1920×1080 ≥5 |
| Steam biblioteca | https://partner.steamgames.com/doc/store/assets/libraryassets | 600×900 / 3840×1240 s/ texto / logo 1280 |
| Steam comunidade | https://partner.steamgames.com/doc/store/assets/community | shortcut 256 ou 512; app icon 184² |
| Steam eventos | https://partner.steamgames.com/doc/store/assets/eventassets | cover 800×450; header 1920×622 |
| Steam overrides | https://partner.steamgames.com/doc/store/assets/overrides | ≤14 dias; localizar texto |
| Steam regras | https://partner.steamgames.com/doc/store/assets/rules | só arte+nome+subtítulo; PG-13 |
| itch | https://itch.io/docs/creators/getting-started | capa 315:250 (630×500); 3–5 shots |
| GitHub | https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/customizing-your-repositorys-social-media-preview | <1 MB; 1280×640 best |
| Discord banner | https://support.discord.com/hc/en-us/articles/360028716472-Server-Banners | ≥960×540 16:9; topo 48 px |
| Telegram | https://core.telegram.org/api/files | foto 800² rec.; anim. ≤1080² |
| Meta OG | https://developers.facebook.com/docs/sharing/webmasters/images/ | ≥1200×630; ≤8 MB; 1.91:1 |
| MDN favicon | https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/link | rel/sizes semântica |
| Press kit | https://github.com/pixelnest/presskit.html | MIT (API do repo) |

[NV] nesta verificação (revalidar no painel): YouTube (247), Twitch px (248),
Discord ícone/convite (246), itch banner/avatar (244), limites de bytes Steam/GitHub-hero.

## 5. Caminho de produção

1. Para o canal-alvo: abrir a URL oficial, anotar data+dimensões na tabela (não reusar a de 12/12/2026 sem reconferir).
2. Rodar `check_assets_dims.py` sobre o pacote do canal; sanar divergência na fonte (240), não no derivado.
3. Conferir manifesto+licenças (§11) e regras do canal (§§ dos briefings 241–253).
4. Salvar snapshots em `docs/evidencias/publicacao-<data>/` e só então publicar.

## 6. Licença e proveniência (ação obrigatória)

Cada publicação referencia a linha do manifesto de cada arquivo; snapshot da licença
de fonte externa presente em `LICENSES/`; cessão FOSS de 183 conferida (bloco 240).

## 7. Acessibilidade e localização

- Item fixo do checklist: alt-text/`og:image:alt` presente; legenda PT dos screenshots;
  `.vtt`/open captions onde o canal é vídeo (247); contraste conferido em miniatura.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Script de dimensões verde p/ o pacote do canal.
- [ ] Toda dimensão publicada tem URL oficial + data de reconferência na tabela.
- [ ] Nenhum [NV] virou fato no canal (preço/data/px de painel constam como ausentes ou são resolvidos antes).
- [ ] Regra específica respeitada: Steam arte+nome, screenshot gameplay real, override ≤14 d localizado, GitHub <1 MB, OG ≤8 MB.

## 9. Riscos, alternativas e pendências [NV]

- Docs mudam sem aviso: reconferência na data é obrigatória; esta tabela é mapa, não prova eterna.
- Painéis (YouTube/Twitch/Discord/itch) escondem px: [NV] até screenshot datado do painel em evidências.
- Falha de script = não publica (fail-closed); divergência se corrige no master 240.
