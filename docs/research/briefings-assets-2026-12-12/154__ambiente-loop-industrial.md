# 154 — Ambiente (loop) Industrial

## Cabeçalho obrigatório

| Campo | Valor |
|---|---|
| ID / arquivo | 154__ambiente-loop-industrial |
| Asset (pt-BR) | Bed ambiente Industrial (Ocupação da Fábrica, Rota Central) |
| Categoria | áudio |
| Onda de criação | bloco 140–157 (áudio) |
| Prioridade | P0 |
| Depende de | 157 (medição; zumbido contínuo é o caso-limite de LUFS) |
| Bloqueia | 156 (linhas "máquinas param"/alarme), leitura da sabotagem |
| Impacto no jogador | identidade da rota · legibilidade direta (parada das máquinas = feedback) |
| Esforço estimado | M — curadoria CC0 de fábrica + loop; stem de vapor é reuse de SFX |
| Estado no repo hoje | ausente |

## 1. Objetivo e papel no jogo

Room tone fabril: máquinas em ciclo, metal e vapor (GDD §13.3). É o bed cuja
**parada** é informação: "o zumbido cessa quando a sabotagem termina" (§13.3) e
"[máquinas param]" é legenda-modelo da síntese §5.2 — ou seja, o bed entra no
barramento de ambiente (157) com ganho controlável por evento, não é loop
decorativo intocável. Ausente: a sabotagem perde seu retorno sonoro principal.

## 2. Direção

Ferrugem/grafite/amarelo de segurança (§13.3 [HIPÓTESE]) em som: ciclo regular
de máquina (não marteladas aleatórias — isso é o pulso de trabalho, ID futuro
de música), zumbido elétrico baixo e vapor esparso. Máx. **2 camadas**:
camada 1 = ciclo de máquinas/zumbido; camada 2 = vapor/ventilação difusa.
LOCKS: ciclo reconhecível e constante (a queda de volume na sabotagem precisa
ser percebível); sem alarme dentro do bed (alarme é evento, 156); sem trilha.
EXCLUDES: fábrica com marca real audível (sino de fábrica famoso), explosões,
sons de guerra.

## 3. Entregáveis (lista fechada)

| Arquivo | Conteúdo | Duração |
|---|---|---|
| `ambiente_industrial_dia.ogg` | camadas 1+2 (loop) | 45–60 s |
| `ambiente_industrial_dia_camada1_maquinas.ogg` | stem ciclo de máquinas + zumbido | 45–60 s |
| `ambiente_industrial_dia_camada2_vapor.ogg` | stem vapor/ventilação difusa | 45–60 s |
| `ambiente_industrial_noite.ogg` | variante noite: ciclo reduzido (menos máquinas) | 45–60 s |
| `ambiente_industrial_noite_camada1_maquinas.ogg` | stem noite camada 1 | 45–60 s |
| `ambiente_industrial_noite_camada2_vapor.ogg` | stem noite camada 2 | 45–60 s |

Parada de sabotagem = automação de ganho no barramento (157), **não** arquivo
novo (síntese §6, stems D: é mixagem).

## 4. Especificações técnicas

- **OGG Vorbis estéreo 128–160 kbps**, loop 45–60 s, pico ≤ −1 dBTP (síntese §5).
- Zumbido contínuo é o pior caso para LUFS integrado de arquivo curto: medir o
  stem inteiro com `ebur128` (I/S/LRA) e TPK com `peak=true` (157) [EV]
  https://ffmpeg.org/ffmpeg-filters.html (§20.10: loga M, S, I, LRA; modo
  `true` sobreamostra para pico verdadeiro).
- Curadoria CC0/CC BY por item no Freesound; a FAQ lista CC0/CC BY/CC BY-NC
  como licenças correntes e o selo é por som [EV] https://freesound.org/help/faq/
- [NV] Itens fabris específicos: nenhum verificado item a item nesta onda —
  confirmar selo na página no download, como em 153.

## 5. Caminho de produção

1. Curadoria: 1 gravação longa de ciclo fabril regular + 1 de vapor/ventilação.
   Critério: ciclo repetível sem evento pontual (queda de chapa, voz).
2. Manifesto antes da cópia + snapshot datado (síntese §11.2).
3. Edição: costura 45–60 s exatamente sobre um ciclo (o loop fecha no ritmo da
   máquina), stems separados, master WAV fora do pacote.
4. Noite (P2): gravação esparsa própria ou camada 1 espaçada por edição —
   registrar método no manifesto.
5. Greybox: CC0 fabril provisório até revisão em engine.

## 6. Licença e proveniência (ação obrigatória)

- CC0 preferencial; CC BY com crédito exato; CC BY-NC fora (síntese §5).
- Manifesto §11.1 + `LICENSES/`; edições com novo hash e nota.
- [NV] Licença de cada item candidato até a página no download.

## 7. Acessibilidade e localização

- Parada das máquinas é evento com legenda própria (156: `[máquinas param]`) —
  o bed `mute` nunca é a única via de informação (GDD §12.4).
- Sem texto falado; pt-BR só nas legendas de 156.

## 8. QA — critérios de aceitação

- [ ] Loop fecha sobre o ciclo da máquina sem salto de ritmo audível.
- [ ] Queda de volume simulada (sabotagem) percebida em ≤0,5 s em engine.
- [ ] TPK ≤ −1 dBTP por stem e no mix dia/noite (`ebur128 peak=true`, 157).
- [ ] Nenhum alarme/voz dentro do bed (audição cega integral do loop).

## 9. Riscos, alternativas e pendências [NV]

- Ciclo fabril CC0 frequentemente vem com vozes/rádio ao fundo — preferir
  gravações de máquina isolada; se só houver com vozes, o bed vira greybox e a
  versão final exige gravação própria (plano/custo de 151, [NV valor]).
- Zumbido saturando o loudness integrado: alvo fica no barramento (157), não
  normalizar stem isolado até estourar o teto de vizinhos.
