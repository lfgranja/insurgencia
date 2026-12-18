# 005 — Spike: partículas GPU (`bevy_hanabi`) × CPU `Mesh3d` no Bevy 0.20.1

> Base: síntese §§0.3, 4, 11–13 + GDD Pilar II (sem magia) via síntese §4. Verificação web ao vivo em 12/12/2026, só primárias (docs.rs/crates.io): **[EV]** com URL; **[NV]** quando o fetch não confirmou.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 005__spike-particulas-hanabi |
| Asset (pt-BR) | Spike de decisão do sistema de partículas: `bevy_hanabi` 0.20 (GPU, *compute shader* = shader de computação) × partículas CPU (`Mesh3d` peças discretas) para os VFX materiais da síntese §4 |
| Categoria | fundação |
| Onda de criação | bloco 003–007 |
| Prioridade | P0 |
| Depende de (IDs) | 003 |
| Bloqueia (IDs) | 055, 056, 057, 058, 059, 060, 061, 062, 063, 064, 065, 066 (VFX materiais) |
| Impacto no jogador | legibilidade de gameplay: canalização, construção, propaganda e gás são lidos em grande parte pelo VFX — sistema errado = feedback lento ou ilegível |
| Esforço estimado | M — compilar contra o pin + 2 emissores de teste (1 GPU, 1 CPU) + medição; sobe para L se `bevy_hanabi` não compilar e exigir fork |
| Estado no repo hoje | ausente: nenhum sistema de partículas no cliente (síntese §0.2 lista animação/partículas como categorias vazias) **[EV local]** |

## 1. Objetivo e papel no jogo

Responder com medição (não com gosto): **qual sistema sustenta os VFX materiais sem violar o Pilar II** (nada de magia/aura — síntese §4)? Candidatos de efeito no spike (síntese §4):

| Efeito-teste (síntese §4) | Liga a | Por que decide o sistema |
|---|---|---|
| Poeira de canteiro (burst) | `construir_barreira`/`construir_ponte` | rajada curta, muitas partículas |
| Folhas de propaganda | conversão 120t / reversão 90t | peças que pousam — candidata natural a CPU `Mesh3d` |
| Aerossol de gás baixo | expulsão sincronia (3 s) | volume contínuo baixo, leitura de perigo |
| Faíscas balísticas | sabotagem (P1) | gravidade+queda — distingue GPU×CPU |

Se o spike atrasar, 055–066 são briefados no escuro. Se nenhum dos dois servir, o fallback é emissor `Mesh3d` mínimo por efeito (mais simples, teto de contagem menor).

## 2. Direção (visual/sonora/de conteúdo)

Direção dos efeitos é da síntese §4 (material, sem magia); este spike fixa **restrições de implementação**:

- **LOCKS:** poeira cinza-marrom; folhas = malha A4 com texto borrado original (nunca textura de IA com texto — síntese §8); gás branco-cinzento **baixo** (nunca verde “tóxico” de fantasia); brilho só com fonte física (metal quente, lâmpada, sol).
- **LOCKS:** contagens são proposta de arte **[NV medição]** (síntese §4) — o spike as mede, não as canoniza.
- **EXCLUDES:** aura/anel de energia/feixe; bolha mágica para escudo (escudo é peça física, síntese §4); qualquer efeito que exija cor como única leitura de estado (daltonismo).

## 3. Entregáveis (lista fechada)

| # | Artefato | Conteúdo |
|---|---|---|
| 1 | Relatório do spike em `docs/research/` | Veredito GPU×CPU por efeito-teste, com números do §8 |
| 2 | Emissor GPU de teste (temporário) | Burst + aerossol via `bevy_hanabi` (billboards, textura radial original) |
| 3 | Emissor CPU de teste (temporário) | Folhas `Mesh3d` com flutter/pouso (33–60 folhas, faixa da síntese §4 proposal) |
| 4 | Registro de compilação contra o pin | Log completo de `cargo check`/build com `bevy = "=0.20.1"` (item decisivo, ver §4) |
| 5 | Textura radial de teste 64×64 PNG | Original, descartável; destino final é dos VFX 055+ |

Nada disto entra no pacote de jogo (003): emissores de teste são evidência.

## 4. Especificações técnicas

| Tema | Fato verificado | Evidência |
|---|---|---|
| Existência/versão | `bevy_hanabi 0.20.0` (2026-11-01) lista dependência `bevy ^0.20`, tamanho-fonte 2,6 MB, “*Hanabi GPU particle system for the Bevy game engine*” | **[EV]** https://docs.rs/crate/bevy_hanabi/latest |
| Licença | “dual-licensed MIT OR Apache-2.0”; `SPDX-License-Identifier: MIT OR Apache-2.0` | **[EV]** mesma página (README embutido) |
| Docs da 0.20.0 no docs.rs | “docs.rs failed to build bevy_hanabi-0.20.0”; último build bom = 0.19.0 | **[EV]** mesma página — risco real de API mal documentada |
| Modelo GPU | Sistema GPU com *compute shaders*, spawn rate/burst, billboards, colisão com depth buffer, features `2d`/`3d` ligadas por padrão | **[EV]** mesma página (README) |
| Compatibilidade declarada | Tabela do README: `bevy_hanabi 0.20` ↔ `bevy 0.20` | **[EV]** mesma página |
| **Compilar contra o pin exato `=0.20.1`** | `^0.20` admite 0.20.1 semvericamente, **mas compilação/execução reais não foram feitas nesta pesquisa** | **[NV]** — é exatamente o teste nº 1 do spike (síntese §0.3/§13.3 já marcava **[NV]**) |
| Pin atual do cliente | `bevy = "=0.20.1"`, features `3d`/`ui` | **[EV local]** `crates/cliente/Cargo.toml:8` |
| Alternativa CPU | Peças `Mesh3d` discretas (folhas/lascas) sem dependência nova — padrão já usado pelo cliente procedural | síntese §4 (proposta) + **[EV local]** cliente atual |

Atenção de dependência: `bevy_hanabi` 0.20.0 depende de `anyhow` e `wgpu ^30` **[EV]** (mesma página) — `anyhow` contrasta com a convenção do repo (erros tipados `thiserror`, sem `anyhow` em produção — AGENTS local). O spike deve registrar esse atrito; adotar a crate pode exigir exceção consciente ou feature que o elimine **[NV — verificar se há feature sem anyhow]**.

## 5. Caminho de produção

1. **Teste de compilação primeiro** (antes de qualquer efeito): branch temporária com `bevy_hanabi = "0.20"` ao lado do pin `=0.20.1`; `cargo check` limpo ou falha documentada. Se falhar → veredito CPU sem insistir.
2. Emissor GPU: burst de poeira (rate configurável, vida curta) + aerossol contínuo baixo.
3. Emissor CPU: folhas `Mesh3d` instanciadas com rotação/flutter e pouso ao fim da vida (4 s — síntese §4).
4. Medir os três cenários do §8 nas duas vias; fotografar em resolução nativa.
5. Relatório com tabela de decisão por efeito (GPU / CPU / híbrido) + custo de dependência (licença, `anyhow`, build docs.rs falho).
6. Greybox = os dois emissores de teste; final só nos IDs 055+ com o sistema escolhido.

## 6. Licença e proveniência (ação obrigatória)

- `bevy_hanabi` (código, se adotado): MIT OR Apache-2.0 **[EV]** — exige texto de licença preservado e linha no manifesto de dependências do projeto (não é asset de pacote, é dependência de build; registrar em `COPYRIGHT.txt`/créditos conforme 257).
- Textura radial e folhas do spike: originais descartáveis.
- Efeitos derivados de pacotes alheios: **fora** — VFX finais nascem de emissores próprios parametrizados (055+), com snapshot de licença se qualquer preset externo for usado.
- **[NV]** confirmar em crates.io/GitHub do detentor (não só no espelho docs.rs) licença e versão exatas no dia da adoção (procedimento 256).

## 7. Acessibilidade e localização

- Gás/poeira/faísca nunca codificam estado só por cor ou só por movimento rápido: pacote visual mínimo = forma + posição (baixo/no alvo) + duração — espelha a redundância som+legenda+visual da síntese §5.2.
- Modo reduzir movimento: emissores devem suportar corte de contagem/velocidade (decisão de implementação dos 055+; o spike registra se a API permite sem fork **[NV]**).
- Sem texto em folha/textura de partícula (texto borrado é forma, não informação — informação vai para HUD/log, síntese §8.2).

## 8. QA — critérios de aceitação (checáveis)

- [ ] `cargo check` contra `bevy = "=0.20.1"` com `bevy_hanabi 0.20` — log arquivado (passa/reprova binário).
- [ ] Burst de poeira: tempo de CPU do frame (mediana/p95 em cena de teste) registrado nas vias GPU×CPU.
- [ ] Aerossol de gás 3 s contínuo legível a ~8 m em captura nativa (screenshot no relatório).
- [ ] 60 folhas CPU pousando sem atravessar o chão em 3 amostras (vídeo ou sequência de frames).
- [ ] Sem queda de frames abaixo do piso GDD §14.1 em 10 min de carga de referência simplificada (mediana ≥58 FPS, p1 ≥45 — **[EV local]** GDD; versão reduzida do spike declara o desvio).
- [ ] Atrito `anyhow` registrado com decisão explícita (adotar exceção / não adotar crate).
- [ ] Tabela final por efeito assinada: GPU, CPU ou híbrido — sem meio-termo não decidido.

## 9. Riscos, alternativas e pendências [NV]

| Risco/pendência | Fallback |
|---|---|
| `bevy_hanabi 0.20.0` não compila no pin exato **[NV]** | CPU `Mesh3d` para tudo; GPU reavaliada em bump futuro de Bevy (decisão SWE) |
| Docs.rs sem build da 0.20.0 **[EV]** → API só por fonte/exemplos | Spike lê exemplos do repositório do detentor; se ilegível, preferir CPU |
| `anyhow` transitivo conflita com convenção tipada do repo **[EV dep; NV solução]** | Não adotar, ou isolar atrás de módulo com erro tipado próprio |
| WebAssembly/compute shader indisponível em alvo secundário **[NV]** | Alvos primários Windows/Linux (GDD §14.1 **[EV local]**); web fica fora do escopo do spike |
| Contagens de partícula da síntese §4 sem medição **[NV]** | Spike entrega faixas medidas; 055+ consomem faixas, não números chutados |
