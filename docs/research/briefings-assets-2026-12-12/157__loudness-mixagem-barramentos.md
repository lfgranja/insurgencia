# 157 — Loudness, mixagem e barramentos

## Cabeçalho obrigatório

| Campo | Valor |
|---|---|
| ID / arquivo | 157__loudness-mixagem-barramentos |
| Asset (pt-BR) | Especificação de medição BS.1770, normalização FFmpeg e barramentos de mixagem |
| Categoria | áudio / fundação |
| Onda de criação | bloco 140–157 (áudio) |
| Prioridade | P0 |
| Depende de | 150–155 (arquivos a medir), síntese §11.2 passo 10 |
| Bloqueia | aprovação final de todo áudio 140–156; QA §8 de cada ID de áudio |
| Impacto no jogador | legibilidade (eventos sobre beds) · conforto (sem estouros nem sussurros) |
| Esforço estimado | S/M — script de medição + tabela de barramentos; sem plugin novo |
| Estado no repo hoje | ausente (nenhum script/medição de áudio no repo) |

## 1. Objetivo e papel no jogo

Padronizar como todo arquivo de áudio (140–155) é medido, normalizado e
misturado: (i) medição objetiva por BS.1770, (ii) normalização offline com
FFmpeg `loudnorm`/`ebur128`, (iii) barramentos com teto de pico verdadeiro e
automações diegéticas (ducking de conversão, parada de sabotagem). Sem este ID,
cada bed/SFX chega com loudness própria e o critério "≤ −1 dBTP" da síntese §5
vira opinião.

## 2. Direção (método)

- **BS.1770 mede; EBU R128 só referencia.** O algoritmo ITU-R BS.1770-5 mede
  loudness subjetiva de programa e nível de pico verdadeiro [EV]
  https://www.itu.int/dms_pub/itu-r/rec/bs/R-REC-BS.1770-5-202311-I!!PDF-E.pdf
  (escopo e recomendações 1–3 do PDF, verificado por download HTTP 200).
- **EBU R128 = referência de broadcast, não alvo do jogo:** a recomendação usa
  loudness média de programa de −23 LUFS e descritores de faixa/pico máximo
  [EV] https://tech.ebu.ch/publications/r128 — útil como vocabulário
  (integrated/LRA/true-peak), **não** como alvo de asserts de jogo.
- Nenhum plugin novo: cruzamento de stem por volume (fade 2 s) e automação de
  ganho por barramento (síntese §6); áudio é apresentação do cliente, nunca
  entra no `sim`/hash determinístico (síntese §6).

## 3. Entregáveis (lista fechada)

| Arquivo | Conteúdo |
|---|---|
| `157__loudness-mixagem-barramentos.md` (este) | método + tabela de barramentos |
| `tools/audio/medir.sh` (a implementar) | relatório `ebur128` (I/S/LRA + TPK) por arquivo, saída JSON/texto |
| `tools/audio/normalizar.sh` (a implementar) | normalização 2-passos com `loudnorm` para loops/beds |

## 4. Especificações técnicas

**Medição (`ebur128`).** O filtro do FFmpeg é um "EBU R128 scanner" que loga
Momentary (M), Short-term (S), Integrated (I) e Loudness Range (LRA); a opção
`peak=true` sobreamostra e loga o pico verdadeiro (TPK/FTPK); opção `target`
padrão −23 LUFS vem do EBU R128 [EV] https://ffmpeg.org/ffmpeg-filters.html (§20.10).

**Normalização (`loudnorm`).** Filtro de normalização EBU R128 com modos linear
e dinâmico, 1 ou 2 passes; mira IL, LRA e pico verdadeiro máximo; padrões do
filtro: `I=-24.0`, `LRA=7.0`, `TP=-2.0` [EV] https://ffmpeg.org/ffmpeg-filters.html
(§8.97). **Os padrões são do FFmpeg, não deste projeto** — os alvos abaixo são
nossos e devem ser passados explicitamente (`I`, `LRA`, `TP`).

**Alvos por barramento** (medidos no arquivo/stem; one-shots curtos pelo pico):

| Barramento | Conteúdo | Integrated (LUFS) | True-peak teto | Nota |
|---|---|---|---|---|
| `master` | saída do cliente | — (sem normalizar o master) | **≤ −1,0 dBTP** | teto da síntese §5/§11.2 |
| `ambiente` | beds 152–155 | −23 LUFS por loop completo (referência EBU) | ≤ −1,0 dBTP | loops longos: 2-pass `loudnorm` |
| `vozes` | 150, 151 | medição por short-term; murmurio −27 LUFS rel. ao bed | ≤ −1,0 dBTP | ducking de conversão −∞ por 2 s |
| `sfx` | one-shots (desafios/UI) | n/a (curtos) → pico + S em audição | ≤ −1,0 dBTP | estalo 0,3 s sem normalizar até clipar |
| `ui` | cliques/foco | n/a | ≤ −3,0 dBTP (conservador) | nunca acima do `sfx` |

**Automações diegéticas (mixagem, não arquivos — síntese §6 stems D):**
conversão = ducking de `vozes`/`sfx` de combate por 2 s; sabotagem = ganho de
`ambiente` (Industrial) → 0; cruzamento entre ilhas = fade de volume 2 s.
**Dual-mono:** mono destinado a estéreo mede errado sem compensação — usar
`dual_mono=true` no `loudnorm`/`ebur128` quando aplicável [EV]
https://ffmpeg.org/ffmpeg-filters.html (§8.97 `dual_mono`; §20.10 `dualmono`).

## 5. Caminho de produção

1. Implementar `medir.sh`: para cada OGG aprovado, rodar `ebur128=peak=true`
   e arquivar I/S/LRA/TPK ao lado da linha do manifesto (§11.1 campo
   `tecnico.loudness`).
2. `normalizar.sh` (só beds/loops): passe 1 mede com `ebur128`; passe 2 aplica
   `loudnorm=I=<alvo>:LRA=<alvo>:TP=-1.0:linear=true` com os `measured_*` do
   passe 1; se o linear falhar (LRA/TP), cai para dinâmico e registra.
3. Fail-closed: arquivo com TPK > −1 dBTP **não** entra no pacote (síntese
   §11.2 passo 10) — normalizar ou rejeitar, nunca "abaixar na orelha".
4. Barramentos nomeados no cliente conforme a tabela acima; automações de §4
   ligadas a eventos do espelho local (nunca ao `sim`).

## 6. Licença e proveniência (ação obrigatória)

- FFmpeg é ferramenta de build local (LGPL — síntese §9 nota auditoria só se
  embarcar); os scripts deste ID são autorais do projeto.
- Cada medição arquivada referencia `sha256` do arquivo medido (manifesto
  §11.1): medição sem hash correspondente é inválida.
- Nenhum arquivo de áudio muda de licença por ser normalizado — edições geram
  novo hash e nota (síntese §11.2 passo 3); CC0/CC BY dos 150–155 prevalece.

## 7. Acessibilidade e localização

- Barramento `vozes` com teto próprio garante que tosse/esforço (150) e
  alto-falante (151) não sejam engolidos pelo bed — par sonoro das legendas
  de 156, nunca substituto delas (§12.4).
- Nenhum controle de acessibilidade altera a regra de 5 s da sincronia
  (GDD §12.4) — aqui só loudness, nunca prazos.

## 8. QA — critérios de aceitação

- [ ] `medir.sh` reprodutível: mesmo arquivo → mesmos I/S/LRA/TPK (±0,1 LU).
- [ ] Todos os OGG 150–155 com TPK ≤ −1 dBTP arquivado no manifesto.
- [ ] Automação de conversão (2 s) e de sabotagem audíveis em engine sem
      cliques de ganho (fade ≥ 50 ms nas bordas).
- [ ] Nenhum alvo EBU −23 LUFS aplicado a one-shot curto (só beds/loops).

## 9. Riscos, alternativas e pendências [NV]

- **LUFS integrado de loop curto** (tosse 1,5 s) é instável: one-shots medem-se
  por TPK + audição — não forçar `loudnorm` nesses arquivos.
- **`loudnorm` linear** pode reverter para dinâmico em material com LRA alto
  [EV §8.97] — registrar o modo efetivo; beds com zumbido (154) são o caso
  mais provável de reversão.
- Versão do FFmpeg local × CI pode divergir nos padrões — fixar alvos explícitos
  nos scripts e registrar `ffmpeg -version` no relatório [NV versões].
