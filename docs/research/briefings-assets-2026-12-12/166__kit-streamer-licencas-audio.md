# 166 — Kit do streamer: licenças de áudio por faixa (disputas Content ID / Audible Magic)

| Campo | Valor |
|---|---|
| ID / arquivo | 166__kit-streamer-licencas-audio |
| Asset (pt-BR) | Kit público por faixa para streamers/criadores: prova de licença pronta para disputar claims automáticas (YouTube Content ID, Audible Magic e afins) |
| Categoria | música (distribuição/suporte) |
| Onda de criação | bloco 160–166 |
| Prioridade | P1 (antes de qualquer trailer/stream oficial) |
| Depende de (IDs) | 160–165 (faixas finais); manifesto §11 da síntese; 240s (press kit/distribuição) |
| Bloqueia (IDs) | 240–254 (loja/press kit não promete "stream-safe" sem este kit) |
| Impacto no jogador | identidade/confiança (criador não perde receita por claim falso) |
| Esforço estimado | S/M — geração do kit a partir do manifesto + revisão por faixa; manutenção contínua |
| Estado no repo hoje | ausente — nenhum áudio embarcado; nenhum kit publicado |

> Termos: **Content ID** (sistema de correspondência de conteúdo do YouTube;
> **claim** = reclamação automática sobre um vídeo) · **Audible Magic**
> (tecnologia de fingerprint/identificação de áudio usada por plataformas —
> comportamento por plataforma **[NV]**, ver §9) · **fingerprint** (impressão
> digital sonora que casa trechos) · **disputa** (contestação formal do claim).

## 1. Objetivo e papel no jogo

Trailer do Insurgência será assistido com som ligado — e cada faixa do jogo
pode disparar match automático em plataformas de criadores. O kit transforma o
manifesto (§11 da síntese) em **prova pronta para colar numa disputa**: por
faixa, quem é o autor, qual licença, onde está a fonte, o que foi editado e
como creditar. Sem o kit, o criador recebe claim, monetização cai e a resposta
depende de escavação manual — exatamente a fricção que a síntese §13.7 marca
como pendente ("kit do streamer (página por faixa) antes de prometer stream-safe").

Escopo honesto: o kit **reduz** disputa; **não garante** ausência de claim.
Fingerprint casa trecho reconhecível mesmo licenciado (ver §5); a prova é a
cadeia de licença, não a invisibilidade do áudio.

## 2. Direção (visual/sonora/de conteúdo)

Kit como documento público neutro (página + arquivo por faixa), tom direto e
copiável: cada faixa com bloco de crédito pronto e bloco de evidência.

LOCKS:
- **Uma página/bloco por faixa embarcada** (nunca "trilha do jogo" genérica): título, autores/intérpretes, fonte, licença com URL, edições (loop/corte/fade), data de aquisição/publicação da fonte.
- Instrução de crédito **antes** da disputa em toda plataforma (padrão Incompetech/YouTube, ver §5) — crédito na descrição/vídeo precede a contestação.
- Aviso visível no topo: faixas CC BY exigem crédito visível; faixas CC0 dispensam crédito (mas o kit as lista mesmo assim, p/ prova); **nenhuma** faixa paga não-transferível entra no kit como "livre" (ver §6).
- Português primeiro, com títulos/fontes originais preservados (EN/FR quando a fonte for).

EXCLUDES: prometer "100% stream-safe/sem strikes" · esconder edição (loop é edição e deve ser declarada) · incluir faixa sem ficha completa · link para mirror não-oficial da licença (sempre URL do detentor/deed).

## 3. Entregáveis (lista fechada)

1. `kit-streamer/README.md` — como usar (creditar → guardar prova → disputar), modelos prontos por plataforma.
2. `kit-streamer/faixas/<slug-da-faixa>.md` — **um arquivo por faixa embarcada final** (stems A/B/C musicais e temas do 164), com os campos do §4.
3. `kit-streamer/indice.csv` — título × licença SPDX × fonte × autor × data (gerado do manifesto, ordenado).
4. Blocos de crédito copiáveis por licença:
   - CC BY (modelo): `"<Título>" por <Autor> (<URL da fonte>) — Licença CC BY 4.0: https://creativecommons.org/licenses/by/4.0/`
   - Encomenda CC0/CC BY (ID 165): mesma forma + crédito coletivo dos detentores.
5. `kit-streamer/disputa-modelos.md` — textos-modelo de disputa p/ YouTube Content ID e texto genérico p/ outras plataformas (Audible Magic: ver **[NV]** §9 — só modelo genérico até fonte primária da plataforma).
6. Capturas/snapshots datados das páginas de licença por faixa, arquivados com o kit (não prints de terceiros; fonte = detentor).

## 4. Especificações técnicas (campos obrigatórios por faixa)

| Campo | Conteúdo |
|---|---|
| Título / ID no jogo | nome do arquivo OGG + célula do ID 160 (contexto) |
| Autores (4 camadas) | composição / letra / intérpretes / fonograma [EV — Commons, §6] |
| Fonte primária | URL do detentor (página da faixa/coleção), **data** de publicação/aquisição |
| Licença | SPDX (`CC0-1.0`, `CC-BY-4.0`) + URL do deed/código + snapshot datado arquivado |
| Edições feitas | loop (pontos), corte, fade, transcodificação WAV→OGG, mixagem (ducking) |
| Crédito exigido | bloco copiável (§3 item 4) + onde exibir (descrição/perfil/créditos do jogo) |
| ISRC (se houver) | código da gravação, quando o detentor o publica [EV — Incompetech FAQ lista ISRCs por faixa] |
| Hash | SHA-256 do arquivo embarcado + caminho no manifesto (§11 síntese) |

## 5. Caminho de produção

1. Congelar a lista final de faixas embarcadas (IDs 152–155 + 161–165 conforme o que entrar de fato).
2. Gerar fichas a partir do **manifesto** (nunca redigitar licença de memória): conferir badge/licença **na página do detentor** por item.
3. Montar blocos de crédito por faixa usando o padrão do detentor:
   - Incompetech CC BY: substituir `Title` pelo título real; crédito visível (descrição de vídeo, seção "Music" em stream, tela de créditos em jogo) [EV — https://www.incompetech.com/music/royalty-free/faq.html].
   - Stream/Twitch: nome + títulos + link da fonte + licença, em perfil overlay ou anúncio ao vivo [EV — https://www.incompetech.com/music/royalty-free/twitchFAQ.html].
   - YouTube Content ID: **creditar na descrição antes de disputar**; seguindo o fluxo da plataforma, o claim sai em até 72 h segundo o detentor [EV — https://www.incompetech.com/music/royalty-free/youtube-contentid.html].
4. Freesound: se houver claim sobre som licenciado, disputar com prova de que o upload na fonte **antecede** a obra claimante (link da página do som + datas) [EV — Freesound FAQ, seção Content ID, https://freesound.org/help/faq/].
5. Publicar kit junto ao press kit (240s) e linkar da página da loja/descrição do jogo; revisar a cada faixa nova (kit desatualizado = kit errado).
6. Greybox até faixas finais: kit com 1 faixa-modelo marcada `EXEMPLO — não embarcada` (nunca publicar sem a marca).

## 6. Licença e proveniência (ação obrigatória)

- CC BY 4.0: crédito apropriado, link para a licença, indicar mudanças [EV — https://creativecommons.org/licenses/by/4.0/deed.pt-br]. CC0: copiar/modificar/distribuir/executar inclusive comercialmente sem pedir autorização [EV — https://creativecommons.org/publicdomain/zero/1.0/deed.pt-br]. CC BY-SA: derivados sob a mesma licença [EV — https://creativecommons.org/licenses/by-sa/4.0/deed.pt-br] → **fora do pacote** (síntese §0.4) e fora do kit como faixa embarcada.
- FMA: licença **por faixa** na página da faixa; créditos devem incluir título/autor/fonte/licença (modelo da FMA) [EV — https://freemusicarchive.org/License_Guide]. FMA-Limited fora [EV — mesma URL]. Freesound: três licenças possíveis por som (CC0/BY/BY-NC) e tabela de remix/atribuição [EV — https://freesound.org/help/faq/]; excluir BY-NC.
- Commons: conteúdo livre irrevogável; 4 camadas por gravação [EV — EN https://commons.wikimedia.org/wiki/Commons:Licensing ; PT-BR https://commons.wikimedia.org/wiki/Commons:Licensing/pt-br ; FR https://commons.wikimedia.org/wiki/Commons:Licensing/fr].
- Incompetech Standard e Jamendo Licensing (pagos): **não transferem ao fork** (síntese §0.4) — se um dia forem usadas fora do pacote (ex.: trailer fechado), o kit deve dizê-lo expressamente, com escopo (projeto/licenciado) e nunca como licença do jogo. Preços **[NV]**: página primária Jamendo https://licensing.jamendo.com/en/pricing e licenças Incompetech https://incompetech.com/music/royalty-free/licenses/ não expuseram valores no fetch direto de 12/12/2026 — não citar cifra sem captura datada.
- Encomendas (ID 165): cessão escrita das 4 camadas + crédito coletivo (Lei 9.610/1998 arts. 29/49/50/92 [EV — https://planalto.gov.br/ccivil_03/leis/l9610.htm]).
- OGA **[NV]** (403 em 12/12/2026): nenhuma faixa OGA entra no kit como verificada.
- Manifesto §11 da síntese é a fonte única: kit gerado dele, com snapshot datado por faixa.

## 7. Acessibilidade e localização

- Kit em pt-BR com blocos copiáveis em texto puro (leitores de tela, sem imagem de texto); contraste ≥4,5:1 na página.
- Títulos estrangeiros preservados + glossário na 1ª ocorrência (Content ID, fingerprint, claim, ISRC).
- Modelos de disputa em pt-BR e EN (formulários de plataforma), sem juridiquês inventado.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Σ fichas do kit == Σ faixas embarcadas no manifesto (contagem conferida por script/lista); zero faixa sem ficha, zero ficha sem faixa.
- [ ] Cada ficha abre a fonte primária e a licença confere com o badge/SPDX declarado (revisão por amostragem integral p/ ≤30 faixas).
- [ ] Blocos de crédito copiáveis colam sem placeholder (`<Título>` resolvido por faixa).
- [ ] Fluxo de disputa testado em ambiente de teste/manual documentado **[NV]** até a 1ª disputa real (registrar resultado).
- [ ] Nenhuma promessa de "stream-safe garantido" no texto (revisão de redação).
- [ ] Kit versionado com data; mudança de faixa exige novo snapshot+hash (§3 item 6).

## 9. Riscos, alternativas e pendências [NV]

- **Audible Magic: [NV]** — nenhuma fonte primária da plataforma foi verificada neste ciclo; política de disputa, prazos e evidências aceitas variam e **não** devem ser afirmados sem a doc oficial. O kit entrega modelo genérico + a mesma prova (licença/ficha) até lá.
- **Content ID casa trecho licenciado**: claim automática pode ocorrer mesmo com licença correta, sobretudo em uso "raw" sem edição [EV — Freesound FAQ]. Mitigação: declarar edições na ficha e disputar com anterioridade+licença, não com invisibilidade.
- Reclamação indevida de terceiros sobre música CC (falso claim) existe e pode levar meses sem pré-registro do detentor [EV — Incompetech Content ID]. O kit não resolve cadastro alheio; orienta escalação ao detentor pelo canal publicado na página primária da faixa.
- **[NV]** Preços Jamendo/Incompetech Standard sem captura primária datada — decisão de exclusão do pacote independe de preço.
- **[NV]** Faixas finais ainda indefinidas (dependem de 152–155/161 GATE/165): kit só fecha após o congelamento; publicar antes apenas como exemplo marcado.
