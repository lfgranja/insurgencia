# Shape — Gás lacrimogêneo na entrada escalonada da Ilha Meio

## Opções consideradas

| Opção | Descrição | Veredito |
|:--|:--|:--|
| A. Punir na expiração da janela | Gás imediato quando a janela fecha incompleta | Rejeitada: pune quem ainda pode chegar dentro da janela e não distingue tentativa de retry legítimo |
| B. Memória da tentativa + punição no retardatário | Guarda a tentativa incompleta por 5 s e pune o próximo sinal | **Escolhida**: reproduz "entrando em 5,2 s" do GDD e preserva retry após a memória |
| C. Zona de gás no mapa | Área espacial com dano contínuo | Rejeitada: exige topologia/posições de ilha não canônicas |

## Decisões de implementação

- `sinalizadores_escalonados: BTreeSet<u64>` e `escalonada_ticks_restantes: u64`
  no `Mundo`, serializados no hash canônico.
- `gas_lacrimogeneo_ticks` e `gas_lacrimogeneo_decimos` no `Jogador`, também no
  hash; os décimos existem para aplicar 15% sem ponto flutuante.
- Dano em décimos: 80/s sem escudo, `GAS_DECIMOS_COM_ESCUDO = 68`/s com escudo,
  derivado de `DANO_GAS_LACRIMOGENEO` e
  `RESISTENCIA_CONTINUA_ESCUDO_PERCENT` (constante deixa de ser reservada).
- `avancar_gas` roda após `avancar_sincronias`, antes de `fase_skills`; credita
  dano quando `gas_ticks % 30 == 0` e expulsa ao chegar a zero.
- Expulsão: posição constante `POSICAO_EXPULSAO_SINCRONIA` e sinal
  `expulsao:<peer>:<tick>`; sem contador novo de partida.
- Cliente: linha `Gás lacrimogêneo: <ticks>` na HUD, lida do espelho local.

## Riscos e mitigação

- **Mudança de contrato documentado** ("late signals start a fresh window"):
  atualizada a documentação (`AGENTS.md`) e o teste que a fixava, que passa a
  afirmar o gás.
- **Determinismo**: nenhum `f64` novo no caminho de dano; décimos inteiros.
- **Escudo absorvendo o gás**: comportamento desejado; o teste usa `escudo_pv=0`
  com `escudo_ticks>0` para observar a resistência no PV.
