# 253 — Badges visuais de build/licença no README

| Campo | Valor |
|---|---|
| ID / arquivo | 253__badges-build-visuais |
| Asset (pt-BR) | Badges (CI, licença, versão, testes) do README/docs |
| Categoria | distribuição |
| Onda de criação | bloco 240–254 (§10 da síntese) |
| Prioridade | P2 |
| Depende de | 002 (símbolo), 240 (masters); dados reais de CI/licença do repo |
| Bloqueia | nada (decorativo/informativo) |
| Impacto no jogador | legibilidade (estado do projeto num relance, sem prometer o que não há) |
| Esforço estimado | S — Markdown + 4 badges; risco é factual, não gráfico |
| Estado no repo hoje | parcial: gates existem (`verify.sh`/CI), badges visuais ausentes |

## 1. Objetivo e papel no jogo

Linha de badges no topo do README dizendo, com link: CI verde, licença do código,
versão e contagem de testes — só o que o repo prova hoje. Não é selo de plataforma
(Steam/itch) nem promessa de release.

## 2. Direção (visual/sonora/de conteúdo)

- **LOCKS:** rótulo+valor legíveis sem cor (texto sempre presente); símbolo de 002 só se não confundir com logo oficial de terceiro.
- **EXCLUDES:** badge "Steam/discord/itch" sem canal aberto; badge dinâmico quebrado
  (404 vira ruído); cor como única portadora do estado (verde/vermelho sem texto).

## 3. Entregáveis (lista fechada)

1. `readme/badges.md` — bloco Markdown copiável (CI, licença, versão do protocolo, nº de testes) com URL de destino por badge.
2. `readme/badges-estaticos/*.svg` — variantes estáticas geradas localmente (fallback quando endpoint dinâmico falhar), com alt-text `![CI: verde](...)`.
3. `readme/badge-notas.md` — para cada badge: fonte do dado, URL oficial do serviço, data da última conferência.

## 4. Especificações técnicas

| Item | Especificação | Fonte |
|---|---|---|
| Formato | SVG (badge) ou Markdown image com alt; dinâmico via endpoint do serviço de CI | projeto; estilo "badge" é convenção, não norma |
| Endpoint/dimensão oficial | GitHub não publica dimensão de badge na doc consultada (245) | [NV] — revalidar no serviço de badge escolhido (ex.: endpoint do GitHub Actions) na data |
| Dado de licença/versão | ler do repo (`Cargo.toml`/`LICENSE`/`PROTOCOL_VERSION`), nunca digitar de memória | [EV local] repo |

Serviços de badge de terceiros (shields.io etc.): licença/termos e disponibilidade
não verificados aqui ⇒ [NV] antes de adotar; preferir badge nativo do provedor de CI.

## 5. Caminho de produção

1. Levantar fatos do repo (CI workflow, licença, versão, testes verdes por `verify.sh`).
2. Montar badges nativos/estáticos; testar cada URL de destino.
3. Registrar fonte+data em `badge-notas.md`; revisar a cada release.

## 6. Licença e proveniência (ação obrigatória)

Manifesto §11 p/ SVGs locais; se houver serviço terceiro, snapshot dos termos/licença
em `LICENSES/` + nota [NV] resolvida antes do uso. Badges não entram no pacote do jogo.

## 7. Acessibilidade e localização

- Alt-text carrega o fato completo ("Build: passando"), cor é redundante.
- Texto do badge em PT-BR no rótulo quando o serviço permitir; valor (ex.: `v1`) neutro.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Cada badge clica e abre a fonte primária (workflow/arquivo) correspondente.
- [ ] Nenhum badge aponta p/ canal/release inexistente.
- [ ] Fallback estático existe p/ badge dinâmico essencial.
- [ ] Renderiza sem imagem quebrada no preview do README (desktop+mobile).

## 9. Riscos, alternativas e pendências [NV]

- Termos/disponibilidade de gerador de badges de terceiros: [NV].
- Badge endossando plataforma (ex.: "linux"/"steam") sem release real = desinformação: omitir.
- Contagem de testes muda por ciclo: fonte = saída do gate, datada.
