# 156 — Legendas sonoras: mapa evento → assinatura → legenda

## Cabeçalho obrigatório

| Campo | Valor |
|---|---|
| ID / arquivo | 156__legendas-sonoras-mapa-eventos |
| Asset (pt-BR) | Mapa canônico de assinaturas sonoras e legendas equivalentes (fonte do ID 022) |
| Categoria | áudio (+ acessibilidade/fundação) |
| Onda de criação | bloco 140–157 (áudio) |
| Prioridade | P0 |
| Depende de | 150, 151, 152, 153, 154, 155 (assinaturas), 157 (ducking/ganhos) |
| Bloqueia | **022** (barra de legendas, bloco 010–024 — consome esta tabela) |
| Impacto no jogador | acessibilidade (GDD §12.4: desligar o áudio não remove informação) |
| Esforço estimado | S — tabela + revisão de texto; implementação é do 022 |
| Estado no repo hoje | ausente (tabela nova; HUD atual não tem barra de legendas — síntese §7) |

## 1. Objetivo e papel no jogo

Cumprir o critério de aceitação do GDD §12.4 ("Desativar todo o áudio não remove
nenhuma informação necessária para completar um Desafio de Ilha") e o de §13.4
("todo evento de Desafio de Ilha tem ao menos um som diegético correspondente e
uma legenda textual"). Este arquivo é a **fonte normativa** que o briefing 022
(barra de legendas) implementa: nenhuma legenda nova nasce dentro do 022 sem
linha aqui. Referências de formato: legendas-modelo da síntese §5.2.

## 2. Direção

Texto curto, pt-BR, entre colchetes, ≤2 linhas na tela (022), sempre com
**emissor/local quando ambíguo**. Contadores dentro da legenda (`1 de 3`,
`2 participantes`) repetem o estado visual (número+forma) — legenda nunca é a
única via: redundância visual obrigatória por linha na tabela (§4).
LOCKS: nenhuma legenda inventa informação que o som não tem; silêncio de
conversão legenda-se como silêncio (não como elogio); nenhuma exclamação épica.
EXCLUDES: legendas `[música dramática]`, `[som misterioso]`, transcrição de
murmúrio inaudível (151: só genérica).

## 3. Entregáveis (lista fechada)

| Arquivo | Conteúdo |
|---|---|
| `156__legendas-sonoras-mapa-eventos.md` (este) | tabela evento → assinatura → legenda → redundância visual |
| `legendas-eventos.json` (a gerar na implementação do 022) | mesma tabela em JSON versionado consumido pela barra de legendas |

Nenhum arquivo de áudio é entregue por este ID — só a tabela.

## 4. Especificações técnicas — TABELA CANÔNICA

| # | Evento (sim/GDD) | Assinatura sonora (ID) | Legenda pt-BR (texto exato) | Redundância visual |
|---|---|---|---|---|
| 1 | Alavanca acionada (1/3, 2/3) | clique mecânico + tríade ascendente por pitch (SFX desafios, síntese §5.1) | `[alavanca — 1 de 3]` / `[alavanca — 2 de 3]` | contador de alavancas + destaque na alavanca |
| 2 | Alavanca completa a sequência | confirmação seca (tríade conclui) | `[alavancas concluídas]` | estado da ilha muda (forma+texto) |
| 3 | Reset de alavanca (erro/tempo) | reset surdo | `[alavancas reiniciadas]` | contador volta a 0 |
| 4 | Sinalizar sincronia (1 e 2 parceiros) | clique por sinalização | `[sincronia — 1 participante]` / `[sincronia — 2 participantes]` | contador "N/3" + anel (022/síntese §7.3) |
| 5 | Sincronia completa (3 em 5 s) | confirmação tríplice | `[sincronia pronta]` | anel fecha + estado "pronta" (cor+forma+número) |
| 6 | Entrada em cascata/fracassada (gás) | hiss contínuo + tosse (150) + baque de expulsão | `[gás lacrimogêneo — tossindo]` | HP descendo (−8/s) + tela de expulsão |
| 7 | Canalização interrompida | estalo mecânico 0,3 s (GDD §13.4) | `[estalo — habilidade interrompida]` | barra de canalização some em 0,8 s |
| 8 | Erro de habilidade (sem Fôlego/condição) | baque surdo seco | `[sem Fôlego]` (ou motivo curto do log) | slot dessaturado + pips |
| 9 | Coleta concluída | "fechou" seco dos 3 timbres materiais | `[coleta concluída]` | flutuadores +N em Suprimentos/Materiais |
| 10 | Construção assentada (barreira/ponte) | assentamento final após marteladas | `[estrutura concluída]` | PV da estrutura + barra de obra |
| 11 | Propaganda lançada | papel sacudindo/folheando | `[panfletos ao vento]` | papel visível no ar |
| 12 | Conversão de Súditos (Propaganda) | ducking de vozes 2 s + papel (síntese §5.1) | `[a multidão silencia — súditos convertidos]` | faixa troca de cor; súditos param |
| 13 | Sabotagem conclui (Industrial) | bed industrial → 0 (154+157) | `[máquinas param]` | estado da máquina/ilha + fumaça cessa |
| 14 | Alarme Industrial | alarme fabril CC0 (duas fontes candidatas, síntese §5.1) | `[alarme da fábrica]` | ícone de alerta na ilha/minimapa |
| 15 | Apito-sino da Floresta | apito-sino diegético (gravar; síntese §5.1) | `[apito-sino — forças de segurança]` | marcador de ameaça no minimapa |
| 16 | Segundo aliado entra (Floresta) | alarme de segurança (§13.3) | `[alarme — segundo aliado na ilha]` | contador de presença "2 ⚠ ×2" |
| 17 | Ilha convertida | swell de camadas → silêncio + papel (síntese §5.1) | `[ilha convertida]` | banner de estado + forma do nó no mapa |
| 18 | Ilha reconquistada | alarme distante | `[ilha reconquistada]` | banner + nó volta ao estado anterior |
| 19 | Autogestão (pulso 30 s) | camadas dos beds + aplauso contido, sem orquestra | `[autogestão]` | bandeiras/papéis no mesmo tick |
| 20 | Escambo / compra | moedas na mão (não jingle eletrônico) | `[moedas — troca concluída]` | −/+ no painel de recursos |
| 21 | Fôlego baixo sustentado | respiração pesada (150) | `[respiração pesada — Fôlego baixo]` | medidor de Fôlego + pips |
| 22 | Alto-falante da Cidade | voz pt-BR de megafone (151) | `[alto-falante: "…"]` (transcrição exata) | ícone de megafone + texto na tela (022) |
| 23 | Murmúrio do Delta | camada vocal do bed (151/155) | `[murmúrio de negociação]` (só se audível como tal) | nenhum (ambiente) |
| 24 | Embarque/partida | bed de cais (155) + cordas | `[partida — embarque]` | contador/tela de embarque em texto |

## 5. Caminho de produção

1. Esta tabela é aprovada como fonte; cada assinatura aponta para o ID de áudio
   que a produz (150–155) ou para automação (157).
2. O ID 022 consome `legendas-eventos.json` gerado **a partir desta tabela**
   (sem redigitar texto à mão — gerar e conferir diff).
3. Revisão de texto pt-BR com o §13.5 (nada de legenda que rotule grupo).
4. Teste obrigatório do critério §12.4: partida com áudio desligado do início
   ao fim completando um Desafio de Ilha só com legendas+visual.

## 6. Licença e proveniência (ação obrigatória)

- Texto autoral do projeto (licença do repo); nenhuma legenda cita fonte de
  terceiros. Transcrições de 151 reusam as cessões de 151.
- Manifesto §11.1 registra este arquivo como fonte do `legendas-eventos.json`
  derivado (hash + nota de geração).

## 7. Acessibilidade e localização

Este ID **é** o artefato de acessibilidade sonora: §12.4 exige texto equivalente
para todo retorno sonoro e distinção por cor+número+forma na sincronia.
- Limite de tela (022): ≤2 linhas, contraste ≥4,5:1, fonte Noto Sans (síntese §7).
- EN/ES: tradução das legendas é [NV] até o glossário do projeto existir;
  manter chaves estáveis por evento (# da tabela) para não quebrar o JSON.

## 8. QA — critérios de aceitação

- [ ] Cada evento sonoro do jogo tem linha nesta tabela (auditoria evento a
      evento contra o log/sim; linha sem evento = remover).
- [ ] Áudio desligado: Desafio de Ilha completável (critério §12.4 reproduzido).
- [ ] `legendas-eventos.json` gerado desta tabela com diff conferido, sem
      texto digitado à mão no 022.
- [ ] Nenhuma legenda com >2 linhas ou sem emissor quando ambíguo (#14–#16).

## 9. Riscos, alternativas e pendências [NV]

- Eventos novos no sim sem linha aqui = legenda esquecida: gate = PR de evento
  novo exige linha nova nesta tabela (registrar em 022/003).
- Assinaturas ainda não produzidas (apito-sino gravar; alarme CC0) podem trocar
  de timbre — a legenda não muda, só a coluna "assinatura" (atualizar ID dono).
