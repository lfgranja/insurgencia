# Research — Gás lacrimogêneo na entrada escalonada da Ilha Meio

Pesquisa externa **não executada**: nenhuma decisão dependente de fonte
externa. A pergunta é interna ao ALVO (o que o GDD canônico exige e o que o
Núcleo faz) e foi respondida por leitura direta do repositório, sem necessidade
de ampliar corpus.

## Fontes internas consultadas (`[EV]`)

| Fonte | Trecho | Uso na decisão |
|:--|:--|:--|
| `docs/GDD - Insurgência.md:1519-1521` (§16.4) | "Entrada pingada (acima de 5 s) aplica gás lacrimogêneo — 8 pontos de dano por segundo e expulsão após 3 s de exposição contínua — e não captura." | Núcleo do comportamento e valores |
| `docs/GDD - Insurgência.md:305-311` (§7.1) | Entrada escalonada expulsa o grupo; 5 s de janela | Regra de janela e punição |
| `docs/GDD - Insurgência.md:664` (§10.5) | "Dano contínuo de gás lacrimogêneo na Rota Central suspende a regeneração enquanto durar." | Suspensão de Fôlego |
| `docs/GDD - Insurgência.md:687-692` (§10.6) | Escudo: "+15% de resistência a dano contínuo"; "reduz em 15% o dano contínuo de gás" | Ativa `RESISTENCIA_CONTINUA_ESCUDO_PERCENT` |
| `crates/sim/src/lib.rs` | `TICKS_JANELA_SINCRONIA = 150`, `registrar_sinalizacao_sincronia`, `avancar_sincronias`, `RESISTENCIA_CONTINUA_ESCUDO_PERCENT` | Comportamento atual |

## Conclusão

O GDD fixa o comportamento e os valores; o Núcleo não os implementa. Não há
ambiguidade que exija decisão canônica nova: a única simplificação necessária é
espacial (o protótipo não tem ilha posicionada), resolvida por um ponto de
expulsão constante documentado como `[HIPÓTESE]`.
