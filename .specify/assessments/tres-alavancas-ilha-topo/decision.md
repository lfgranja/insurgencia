# Decision — Desafio das Três Alavancas da Ilha Topo (ciclo 063)

**Data**: 2026-12-07 · **R1**: `go` · **Âncora**: `origin/dev = ca06491` · **Sessão**: `20261207T120000Z-tres-alavancas`.

## Veredito

**go** — `sinalizar_alavanca` deixa de ser no-op e passa a implementar o Desafio das Três Alavancas
da Ilha Topo (GDD §16:1502, 1519-1521), com validação de alcance, estado determinístico no núcleo,
captura persistente da ilha, cobertura de hash e consumidor no cliente Bevy.

## Scorecard (impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹, escala 1–5, denominador 3125)

| Critério | Nota | Justificativa |
|---|---:|---|
| Impacto | 4 | Fecha um critério de aceitação do MVP e dá efeito material a uma ação já aceita pelo contrato. |
| Confiança | 4 | Regra explícita no GDD e código local simples de estender; sem dependência externa. |
| Fechamento | 4 | Fecha BF-015b e habilita a captura da Ilha Topo no protótipo. |
| Esforço⁻¹ | 3 | Sim + cliente + testes + artefatos, sem tocar Cargo/protocolo/rede. |
| Risco⁻¹ | 4 | Mudança aditiva, sem migração e com hash coberto por testes. |

**Score**: `4 × 4 × 4 × 3 × 4 = 768/3125`.

## Alternativas descartadas

- BF-002d..v (habilidades restantes): mesmo custo, menor fechamento imediato de um critério de MVP já
  documentado como pendente.
- BF-014 (HUD `hash_estado`): diagnóstico, não muda o jogo (`fechamento` baixo).
- BF-001 (rede/5v5): bloqueado por autorização e por ausência de Lightyear nos manifestos.

## Consequências

- `CodigoRecusa` passa de 14 para 15 variantes (`AlavancaForaDeAlcance`).
- `hash_estado` muda de composição; nenhum literal de hash do sim é usado em teste.
- R6 permanece fora da sequência executável (constituição v1.2.2): **N/A**, sem issue simulada.
- Promoção `dev → main` e deploy continuam exclusivos do SWE.
