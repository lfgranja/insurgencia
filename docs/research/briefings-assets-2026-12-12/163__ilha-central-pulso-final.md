# 163 — Ilha Central: pulso final de autogestão (convergência diegética)

| Campo | Valor |
|---|---|
| ID / arquivo | 163__ilha-central-pulso-final |
| Asset (pt-BR) | Pulso sonoro final na Ilha Central (sino, bandeiras, papéis e camadas das ilhas convergindo no tick de autogestão) |
| Categoria | música |
| Onda de criação | bloco 160–166 |
| Prioridade | P1 |
| Depende de (IDs) | 160 (matriz), 162 (disputa dos Nós), 161 **somente se GATE resolvido**; beds 152–155; VFX "pulso de autogestão" (055–066) |
| Bloqueia (IDs) | 164 (pós-partida reutiliza a cauda, sem tema novo) |
| Impacto no jogador | identidade (a vitória é Autogestão, não destruição) + legibilidade do fim de partida |
| Esforço estimado | M — mixagem de convergência + sincronia ao tick; gravação de sino/bandeiras/papéis |
| Estado no repo hoje | ausente — nenhum áudio no cliente (síntese §0.2 [EV local]) |

> Termos: **pulso** (evento periódico de 900 ticks = 30 s a 30 Hz, síntese §4) ·
> **stem** (ID 160) · **one-shot** (som curto por evento).

## 1. Objetivo e papel no jogo

A vitória no Insurgência é **Autogestão na Ilha Central** (AGENTS do repo; GDD §6),
não destruição da base inimiga. Este ID define o som desse instante: no mesmo tick
do pulso de autogestão (900t/30 s), **sino + bandeiras + papéis** (VFX da síntese
§4) ganham correspondência sonora, e as camadas A das ilhas convertidas sobem
juntas por um ciclo antes de assentar em I1 (síntese §5.1: "autogestão = camadas
das ilhas + aplauso contido (sem orquestra)"). Não há fanfarra, tema de vitória
nem sting de derrota — o §13.4 veda música de derrota para o gás e nenhum arquivo
orquestral no MVP; o fim de partida precisa soar como o mundo inteiro trabalhando
junto, não como pódio.

Se ausente: fim de partida só visual/HUD; fallback MVP válido (I1 contínuo), mas
perde-se o único momento em que a arquitetura de stems "paga" a promessa coletiva.

## 2. Direção (visual/sonora/de conteúdo)

Convergência de fontes reais do mundo: sino de estrutura, tecido de bandeira ao
vento, papel de panfleto, aplauso **contido** (gente real, sem coro orquestral).

LOCKS:
- Alinhamento ao tick do evento do espelho local (sino+bandeiras+papéis no mesmo tick, síntese §4): divergência >0,5 s reprova.
- I3 só no ciclo do pulso (≤30 s), com retorno por fade de 2 s a I1 — nunca sustentado, nunca repetido como refrão.
- Hierarquia: sino (marca o tick) > papéis/bandeiras (textura) > camadas das ilhas (corpo) > aplauso contido (respiração, nunca pico).
- Nos dos itens 3 nós (Produção/Comunicação/Segurança) convertem por som diegético próprio (motor assenta, antena cala, painel acende) antes do pulso pleno.

EXCLUDES: fanfarra/tema de vitória · coro · orquestra · sino de igreja como
assinatura religiosa (sino de estrutura/torre de trabalho, sem cruz/imagem) ·
aplausos de biblioteca sem fonte · qualquer melodia-tema (isso é ID 164, módulo opcional).

## 3. Entregáveis (lista fechada)

1. `audio/central_sino_pulso.ogg` — sino de estrutura, 3 ataques utilizáveis do mesmo take (um por ciclo de 30 s).
2. `audio/central_bandeiras_papel.ogg` — tecido + papel no vento, loop 30 s casado ao ciclo.
3. `audio/central_aplauso_contido.ogg` — aplauso breve e contido, ≤8 s, sem loop (one-shot longo).
4. `audio/central_no_producao_assenta.ogg`, `central_no_comunicacao_cala.ogg`, `central_no_seguranca_acende.ogg` — resolução diegética por Nó (one-shot cada).
5. `audio/central_convergencia_mixmapa.md` — mapa de mixagem do ciclo: quais beds (152–155) sobem, em que ordem, por quantos dB (tabela fechada, sem áudio).
6. Se GATE do 161 = sim: `audio/pulso_central_I3.ogg` (quatro pulsos convergindo) — caso contrário, célula `—` (ver §9).
7. Legendas-modelo do pulso (pt-BR) para a barra de legendas: `[sino — pulso de autogestão]`, `[bandeiras e papéis ao vento]`, `[as ilhas trabalham juntas]`.

## 4. Especificações técnicas

- OGG Vorbis; loops 30 s (ciclo 900t a 30 Hz) estéreo 128–160 kbps; one-shots mono 96–128 kbps; masters WAV fora do pacote; pico ≤ −1 dBTP [EV — síntese §0.3/§5].
- Sincronia A/V: ataque do sino dentro de ±0,1 s do tick do evento no espelho local.
- Fades de 2 s na convergência e no retorno a I1 [EV — síntese §6]; aplauso sob o bed, nunca acima do sino.
- Σ bytes no teto de áudio §11.3; fora do `sim`/hash [EV — síntese §6/§11.3].

## 5. Caminho de produção

1. Capturar o tick de autogestão no espelho local (evento já previsto p/ VFX, síntese §4) e mapear os 3 Nós à conversão sonora.
2. Gravar/encomendar sino, bandeiras/papéis e aplauso (protocolo ID 165 p/ sessão com gente real; cessão escrita) ou curar CC0/CC BY item a item.
3. Montar mapa de convergência (entregável 5) a partir dos beds 152–155 aprovados — sem baixar beds neste ID.
4. Greybox: sino único CC0 + retorno a I1; final só com gravações aprovadas e QA §8.
5. Se GATE (161) permitir: adicionar I3 convergente; se não, documentar célula `—` e seguir.

## 6. Licença e proveniência (ação obrigatória)

- Gravações com pessoas (aplauso, multidão): cessão/autorização escrita de todos os identificáveis; voz/imagem associadas à atuação exigem autorização (Lei 9.610/1998, arts. 90–92, direitos dos intérpretes [EV — https://planalto.gov.br/ccivil_03/leis/l9610.htm]) e inclusão audiovisual com autorização prévia expressa (art. 29, V [EV — mesma fonte]).
- Quatro camadas conferidas (composição/letra/intérpretes/fonograma) [EV — https://commons.wikimedia.org/wiki/Commons:Licensing/pt-br , seção de gravação sonora].
- Fontes de biblioteca só CC0/CC BY por item: Freesound [EV — https://freesound.org/help/faq/]; Commons conteúdo livre [EV — https://commons.wikimedia.org/wiki/Commons:Licensing/fr (FR)]; FMA por faixa, Limited/NC/ND fora [EV — https://freemusicarchive.org/License_Guide].
- Deeds CC: BY crédito+link+mudanças [EV — https://creativecommons.org/licenses/by/4.0/deed.pt-br]; CC0 sem autorização [EV — https://creativecommons.org/publicdomain/zero/1.0/deed.pt-br]; BY-SA fora do pacote (CompartilhaIgual em derivados) [EV — https://creativecommons.org/licenses/by-sa/4.0/deed.pt-br].
- OGA **[NV]** (403, 12/12/2026). Preços Jamendo/Incompetech Standard **[NV]** sem captura primária datada.
- Direitos morais irrenunciáveis (art. 27) — crédito de intérpretes preservado inclusive com cessão patrimonial [EV — planalto/MinC FAQ item 3, https://www.gov.br/cultura/pt-br/assuntos/direitos-autorais/perguntas-frequentes/perguntas-frequentes].
- Manifesto + snapshot datado antes do git (síntese §11).

## 7. Acessibilidade e localização

- Pulso final inteiro descrito em legenda (o evento não depende de áudio): `[sino — pulso de autogestão]`, `[a ilha inteira aplaude contida]`.
- Nenhuma informação de vitória só no sino: HUD/bandeiras anunciam Autogestão com texto (forma+número).
- Reduzir movimento (vídeo) não afeta áudio; modo "sem aplausos" não é requisito — silenciar música não apaga o evento (Idem ID 160 §7).

## 8. QA — critérios de aceitação (checáveis)

- [ ] Ataque do sino a ±0,1 s do tick (medição em captura minimizada com log do espelho).
- [ ] Hierarquia de mixagem respeitada (sino audível por cima do aplauso em todas as ilhas).
- [ ] Retorno a I1 por fade de 2 s ao fim do ciclo; zero repetição de refrão.
- [ ] Audição cega: nenhum ouvinte descreve o trecho como "fanfarra/tema de vitória" (2 revisores independentes).
- [ ] Pico ≤ −1 dBTP; manifesto completo; zero arquivo de biblioteca sem ficha por item.
- [ ] Se I3 (161) ausente por GATE: teste passa igualmente sem a célula (documentado).

## 9. Riscos, alternativas e pendências [NV]

- **Depende do GATE do ID 161 para a célula I3 convergente** — sem decisão, entregar itens 1–5 e 7 (fallback conforme).
- **[NV]** Disponibilidade de sino real gravável e de grupo p/ aplauso contido: encomenda (ID 165) com prazo **[NV]**.
- Risco de soar religioso (sino): mitigar com timbre de torre de trabalho/placa metálica; revisão com direção de arte/contéudo.
- **[NV]** Tick exato do pulso na âncora atual do sim (§0.1 síntese): reconciliar antes de fixar ±0,1 s como trava de build.
