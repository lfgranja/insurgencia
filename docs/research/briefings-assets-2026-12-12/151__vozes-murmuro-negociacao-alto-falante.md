# 151 — Vozes de murmúrio de negociação e alto-falante (pt-BR gravado)

## Cabeçalho obrigatório

| Campo | Valor |
|---|---|
| ID / arquivo | 151__vozes-murmuro-negociacao-alto-falante |
| Asset (pt-BR) | Murmúrio de negociação do Delta + anúncios de alto-falante da Cidade (pt-BR) |
| Categoria | áudio |
| Onda de criação | bloco 140–157 (áudio) |
| Prioridade | P0 (murmúrio) / P1 (alto-falante inteligível) |
| Depende de | 150 (barramento/método de cessão), 156 (legendas das falas) |
| Bloqueia | 153 (camada de multidão da Cidade), 155 (camada de negociação do Delta) |
| Impacto no jogador | identidade (Delta/Cidade soam brasileiros) · imersão diegética (§13.3) |
| Esforço estimado | L — gravação em grupo + edição; depende de cessões escritas |
| Estado no repo hoje | ausente |

## 1. Objetivo e papel no jogo

A síntese §5.1 decide: **murmúrio de negociação e alto-falante gravam-se em
pt-BR** — "multidão estrangeira não é 'neutra'". O murmúrio é a camada vocal do
Delta do Comércio ("vozes de negociação", GDD §13.3); o alto-falante é o elemento
sonoro da Cidade ("alto-falantes de propaganda", §13.3). Se ausentes, os beds de
153/155 ficam só com room tone — fallback aceitável para o MVP-greybox, mas o
Delta perde sua assinatura (§13.3) e a tabela de 156 fica com duas linhas sem som.

## 2. Direção

- **Murmúrio (Delta):** fragmentos reais de negociação em pt-BR (preços, trocas,
  saudações) a distância de feira — inteligíveis só de perto e por acaso; a
  camada entra no bed sob o room tone, nunca como diálogo dirigido ao jogador.
- **Alto-falante (Cidade):** voz pt-BR real, com banda limitada de megafone
  (corta-graves ~300 Hz, presença 1–3 kHz, leve distorção), frases curtas de
  aviso/convocação redigidas no projeto (sem slogan de marca real, sem imitação
  de pessoa pública). P1: versão semi-inteligível; a versão plenamente
  inteligível é P2 com casting completo (§5.1 da síntese).
LOCKS: pt-BR brasileiro real; nenhuma voz estrangeira como "multidão neutra";
nenhum estereótipo de sotaque como piada; nenhuma fala sobre grupo étnico/religioso.
EXCLUDES: TTS/clonagem de voz [NV jurídico — não usar sem parecer], áudios de
multidão de banco estrangeiro, falas de filmes/séries.

## 3. Entregáveis (lista fechada)

| Arquivo | Conteúdo | Duração-alvo |
|---|---|---|
| `voz_murmuro_delta_01.ogg` | grupo 4–8 pessoas negociando (loop) | 45–60 s |
| `voz_murmuro_delta_02.ogg` | idem, outra tomada/grupo (loop) | 45–60 s |
| `voz_altofalante_cidade_01.ogg` | aviso curto nº 1 (frase pt-BR, banda megafone) | 4–8 s |
| `voz_altofalante_cidade_02.ogg` | convocação nº 2 | 4–8 s |
| `voz_altofalante_cidade_03.ogg` | aviso nº 3 | 4–8 s |
| `roteiro-altofalante.md` (fora do pacote) | texto exato gravado, locutor e data de cada tomada | — |

Loops estéreo entram nos beds de 153/155 como **segunda camada** (máx. 2/ilhas).

## 4. Especificações técnicas

- Beds/loops: **OGG Vorbis estéreo 128–160 kbps**; alto-falante one-shot mono
  96–128 kbps; pico ≤ −1 dBTP (síntese §5). Gravação master WAV 48 kHz/24-bit
  fora do pacote.
- Medição por barramento em 157 (`ebur128`: I/S/LRA + `peak=true` para TPK) [EV]
  https://ffmpeg.org/ffmpeg-filters.html (§20.10 `ebur128`).
- Por que gravar e não reutilizar CC0 estrangeiro: a FAQ do Freesound orienta
  pedir permissão ao gravar uma pessoa identificável e não garante que sons
  subidos por terceiros estejam limpos de direitos de terceiros [EV]
  https://freesound.org/help/faq/ — para vozes em pt-BR isso é decisivo: a
  curadoria CC0 brasileira de multidão é [NV] e não foi verificada nesta onda.

## 5. Caminho de produção (plano de gravação)

1. **Roteiro:** 12–20 fragmentos de negociação pt-BR de 2–6 s (feira/troca de
   materiais) + 3 frases de alto-falante aprovadas no texto; revisar contra
   §13.5 do GDD (sem estereótipo) antes de gravar.
2. **Elenco:** grupo voluntário de 4–8 pessoas para o murmúrio (gravar em
   ambiente com eco curto de feira) + 1 locutor(a) para o alto-falante.
   Nada de menores sem responsável presente; nada de vozes reconhecíveis de
   terceiros sem cessão.
3. **Cessões escritas (antes da sessão):** termo por participante cobrindo (i)
   uso em jogo FOSS, (ii) distribuição irrestrita do arquivo master/derivado,
   (iii) renúncia a crédito obrigatório ou crédito coletivo conforme escolha,
   (iv) proibição de uso para clonagem/TTS. Sem termo assinado, a tomada é
   descartada — regra fail-closed (§11.2 da síntese).
4. **Sessão:** gravador portátil + microfone cardioide próximo (locutor) e
   par espaçado (grupo); 3+ tomadas por fragmento; registrar roteiro e
   participantes em `roteiro-altofalante.md`.
5. **Edição:** montar loops sem costura (crossfade interno 2 s), processar o
   alto-falante (HP 300 Hz + presença + saturação leve), exportar masters fora
   do pacote; OGG finais com hash novo no manifesto.
6. **Alternativa greybox:** até a sessão ocorrer, 153/155 usam room tone CC0
   estrangeiro **só** como placeholder marcado `estado: greybox` — nunca
   apresentado como "neutro" definitivo.

## 6. Licença e proveniência (ação obrigatória)

- Obras derivadas de gravação própria: licenciar como **CC0 ou CC BY 4.0** por
  cessão escrita dos participantes + do organizador da sessão (4 camadas:
  execução, gravação, texto, edição). Texto das frases: autor do projeto cede
  nas mesmas condições.
- Campos do manifesto §11.1 por arquivo (`licenca_spdx, fonte_url` = "gravação
  original, sessão DD/MM/AAAA", `autor` = coletivo/indivíduo conforme termo,
  `data_aquisicao`, `sha256`, `restricoes: cessão em LICENSES/`).
- [NV] Modelo jurídico do termo de cessão de voz no Brasil (direito de imagem/
  voz, art. 20 do Código Civil) — revisar com assessoria antes da sessão;
  **nenhum valor/preço é afirmado neste briefing** (custo = risco, §9).

## 7. Acessibilidade e localização

- Murmúrio: legenda genérica `[murmúrio de negociação]` (156) — não transcrever
  fragmentos inaudíveis.
- Alto-falante inteligível: transcrição exata em 156 (`[alto-falante: "…"]`) —
  desligar o áudio não remove a informação (GDD §12.4).
- pt-BR é o idioma de gravação; EN/ES são [NV] até roteiro/tradução aprovados.

## 8. QA — critérios de aceitação

- [ ] Termo de cessão assinado arquivado para **cada** voz nos arquivos finais.
- [ ] Audição cega: pt-BR inequívoco no murmúrio próximo; alto-falante
      inteligível em 3 audições com fone comum; banda de megafone sem chiado.
- [ ] Loops 45–60 s sem costura audível em 3 repetições consecutivas.
- [ ] `ebur128 peak=true`: TPK ≤ −1 dBTP (157); beds medidos por barramento.

## 9. Riscos, alternativas e pendências [NV]

- **Custo/tempo como risco:** sessão + direção + edição consomem agenda de
  equipe voluntária [NV valores] — mitigar com sessão única enxuta e roteiro
  fechado; se não houver janela, o fallback greybox (§5 passo 6) sustenta o MVP.
- **Jurídico:** cessão de voz mal redigida contamina o pacote inteiro — termo
  revisado e arquivos marcados `restricoes` até aprovação.
- **Clonagem/TTS:** fora até parecer jurídico [NV]; não tratar voz CC0 alheia
  como autorização para sintetizar novas falas.
