# Decision — Gás lacrimogêneo na entrada escalonada da Ilha Meio

- **Sessão**: `20261207T223000Z-ciclo-064`
- **Critério**: `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, escala 1–5, denominador **3125**
- **Veredito: go** (R1)

## Scorecard único do ciclo

| Candidato | I | C | Fch | E⁻¹ | R⁻¹ | Pontuação | Consumidor |
|:--|--:|--:|--:|--:|--:|--:|:--|
| **Gás da entrada escalonada (Ilha Meio)** | 4 | 4 | 5 | 3 | 4 | **960/3125** | jogador no cliente + CLI headless |
| Habilidades restantes (BF-002d..v) | 4 | 3 | 3 | 2 | 3 | 216/3125 | jogador |
| Mapa/rotas (BF-003) | 4 | 3 | 3 | 2 | 3 | 216/3125 | jogador |
| HUD de `hash_estado` (BF-014) | 2 | 5 | 1 | 5 | 5 | 250/3125 — diagnóstico, `fechamento` baixo | jogador |
| `contratos` consumidos (BF-013) | 5 | 2 | 5 | 1 | 2 | 100/3125 | protocolo |
| Rede real (BF-001) | 5 | 2 | 5 | 1 | 1 | 50/3125 — **inelegível** (autorização/ADR-004) | SWE decide |

## Justificativa

O critério §16.4 da Ilha Meio é um dos poucos do MVP que estão inteiramente
definidos e **não** implementados, e o Núcleo carrega uma constante explicitamente
reservada para ele (`RESISTENCIA_CONTINUA_ESCUDO_PERCENT`). Implementar gás fecha
duas lacunas de uma vez — a punição da entrada escalonada e a resistência
contínua do escudo —, muda comportamento observável (vida, posição, sinais, hash)
e mantém o custo dentro de um PR. Alternativas de habilidade e de mapa dependem
de primitivas ou de topologia ainda não canônicas; as demais são governança,
diagnóstico ou bloqueadas por autorização.

## DoD (antes da implementação)

- **Comportamento**: entrada escalonada em até 5 s após uma tentativa incompleta
  aplica 24 de dano (20 com escudo), suspende a regeneração por 3 s e expulsa
  para `(0,0, -6,0)` sem iniciar o desafio.
- **Consumidor**: jogador do cliente Bevy (HUD `Gás lacrimogêneo`) e automação
  do `insurgencia-servidor`.
- **Comando que prova**: `cargo test -p insurgencia-sim --test simulacao` com os
  seis testes nomeados em `define.md`.
- **Item do `backlog_de_fechamento`**: critério da Ilha Meio em GDD §16.4 e
  ativação de `RESISTENCIA_CONTINUA_ESCUDO_PERCENT` passam a `fechado`.
