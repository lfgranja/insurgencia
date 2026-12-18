# 236__poster-thumbnail-trailer — Poster e thumbnail do trailer

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 236__poster-thumbnail-trailer |
| Asset (pt-BR) | Frame-poster limpo 1920×1080 (sem texto) para Steam/YouTube + variantes candidatas |
| Categoria | vídeo |
| Onda de criação | bloco 229–239 (entregáveis externos de vídeo) |
| Prioridade | P0 |
| Depende de (IDs) | 229 (master pré-cards), key art 178–189 (só referência) |
| Bloqueia (IDs) | 239 |
| Impacto no jogador | identidade (primeiro frame antes do play) |
| Esforço estimado | S — extração de 3 frames candidatos + QC em miniatura |
| Estado no repo hoje | ausente — categoria vídeo vazia (§0.2 da síntese) |

## 1. Objetivo e papel no jogo

É a imagem parada que anuncia o trailer **antes** de ele tocar (poster no
player) e a miniatura que o representa na loja. Deve vender o jogo num frame
só: grupo ≥2 em ação coletiva reconhecível (sincronia 3/3 ou autogestão),
**sem texto queimado** — título/logo vivem nas cápsulas da loja (§10 da
síntese), não neste frame. Sem ele, a Steam usa um frame automático que pode
cair num segundo morto ou com card de legenda.

## 2. Direção (visual/sonora/de conteúdo)

Frame **do vídeo** (exigência Steam, §4), conteúdo único do trailer, sem texto
[EV abaixo]. Candidatos: (A) hook 0–5 s sincronia 3/3; (B) propaganda com
Súdito convertendo; (C) autogestão Ilha Central (bandeiras+papéis). Escolher 1
principal + 1 reserva pela legibilidade em miniatura (§8).
LOCKS: frame real do master §229 pré-overlays; grupo ≥2 no principal.
EXCLUDES: key art ilustrada como poster (não é frame), texto/logo sobreposto,
frame com HUD cortado/ilegível em 232 px.

## 3. Entregáveis (lista fechada)

1. `236_poster_trailer_principal_1920x1080.png` (frame escolhido, sem texto).
2. `236_poster_trailer_principal_1920x1080.jpg` (mesma imagem p/ upload onde só JPG).
3. `236_poster_candidato-B_propaganda_1920x1080.png` · 4. `236_poster_candidato-C_autogestao_1920x1080.png` (reservas).
5. `236_thumb_preview_232x130.png` + `236_thumb_preview_600x380.png` (prévias de QC nos tamanhos gerados — não são upload).
6. Linhas de manifesto (síntese §11).

## 4. Especificações técnicas

- **Steam [EV, EN/PT/FR]:** a Steam gera sozinha poster 600×380 e thumbnail
  232×130; para usar imagem própria ela **deve ser um frame do vídeo** em
  **1920×1080 .jpg ou .png**; boa prática: frame representativo do conteúdo
  único e **evitar texto** — <https://partner.steamgames.com/doc/store/trailer> ·
  <https://partner.steamgames.com/doc/store/trailer?l=portuguese> ·
  <https://partner.steamgames.com/doc/store/trailer?l=french>.
- **YouTube:** thumbnail recomendada é enviada pelo Estúdio — dimensões
  oficiais vigentes = **[NV]** nesta pesquisa (revalidar no painel de upload;
  aqui entrega-se o master 1920×1080 do qual qualquer thumb padrão deriva).
- Resolução comum e frame real evitam os erros de processamento que a Steam
  lista (resolução incomum é a causa mais comum de falha [EV, URLs acima]).

## 5. Caminho de produção

1. Extrair candidatos A/B/C do master §229 **antes** da queima de cards/legendas.
2. QC em miniatura (232×130 e 600×380 simulados, §8); escolher principal+reserva.
3. Exportar PNG (master) + JPG (upload); arquivar timecode de origem no manifesto.
4. Subir como poster customizado na Steam; conferir render pós-encode (§9).

## 6. Licença e proveniência (ação obrigatória)

- Frame é captura própria in-engine (220–228/§229) — proveniência = linha de
  manifesto com timecode-fonte (síntese §11); nenhum asset de terceiros neste ID.
- Ferramentas só de extração/encode local: FFmpeg **LGPL [EV]**
  <https://ffmpeg.org/legal.html>; Hyperframes Apache-2.0 não é necessário
  aqui [EV: <https://github.com/heygen-com/hyperframes/blob/main/LICENSE>].
- IA de imagem **não** gera poster canônico (síntese §8: logo/texto nunca por
  IA; frame deve ser do vídeo por regra Steam [EV, §4]).

## 7. Acessibilidade e localização

- Poster sem texto é também acessibilidade: texto da loja vive em HTML
  legível por leitor de tela, não queimado na imagem.
- Silhueta do grupo deve ler-se em daltonismo: ação por posição/número
  ("3/3"), não só pela cor da faixa de equipe (GDD §12.4).
- Alt/redundância: nome+descrição em texto na página (fora deste ID).

## 8. QA — critérios de aceitação (checáveis)

- [ ] Principal é frame identificável do §229 (timecode no manifesto); 1920×1080 PNG+JPG.
- [ ] **Zero texto/card queimado** no principal (conferir pixel a pixel).
- [ ] Em 232×130 simulado: grupo e ação legíveis sem zoom.
- [ ] Pós-upload, poster exibido na página confere com o arquivo (screenshot arquivado).

## 9. Riscos, alternativas e pendências [NV]

- Se todos os frames candidatos tiverem card queimado próximo, voltar à
  captura limpa (220–228) em vez de "limpar" texto por edição — edição
  destruiria a exigência de frame do vídeo [EV §4].
- Thumb oficial do YouTube = [NV] até revalidar no Estúdio (§4).
- Troca de poster exige re-encode conferido; fila Steam pode demorar [EV §4 do §229].

---
