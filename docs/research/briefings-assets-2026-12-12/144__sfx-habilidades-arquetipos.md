# 144 — SFX de habilidades: esqueleto de canalização e arquétipos (24 habilidades do GDD §10)

| Campo | Valor |
|---|---|
| ID / arquivo | 144__sfx-habilidades-arquetipos |
| Asset (pt-BR) | Esqueleto sonoro de habilidades (cast/canaliza/completa/interrompida/erro) + 6 arquétipos materiais |
| Categoria | áudio |
| Onda de criação | bloco 140 |
| Prioridade | P0 |
| Depende de (IDs) | 140, 142, 143, 145, 146, 147 |
| Bloqueia (IDs) | — (todo som de habilidade/QWER passa por este esqueleto) |
| Impacto no jogador | legibilidade máxima — distingue gesto, progresso, conclusão e falha sem olhar |
| Esforço estimado | XL — 24 mapeamentos + 6 arquétipos + esqueleto; reutilização é a economia |
| Estado no repo hoje | ausente — habilidades do sim sem camada sonora (síntese §0.2) **[EV local]** |

## 1. Objetivo e papel no jogo

Toda habilidade Q/W/E/R soa em cinco tempos (síntese §5.1): **cast** (gesto material de início) → **canaliza** (loop de trabalho, só quando há canalização) → **completa** (fecho seco) → **interrompida = estalo de exatamente 0,3 s** (GDD §13.4: “apenas um estalo mecânico de 0,3 s [HIPÓTESE], sem alerta musical”) **[EV]** → **erro surdo** (recusa sem recurso). Sobre esse esqueleto, seis **arquétipos** cobrem as 24 habilidades nomeadas do GDD §10 com timbres materiais: impacto, escudo, armadilha, vapor/sabotagem, escambo (moedas na mão) e papel. Liga aos 19 comandos `ACOES_PERMITIDAS` do sim `origin/dev` **[EV]** e às execuções do §10 (imediatas 0,2–0,5 s não têm loop; canalizações 1–4 s têm). Sem isto, completar vs. interromper é indistinguível por áudio — falha direta no critério do GDD §12.3 (“Canalização interrompida”: barra quebra + estalo, sem trilha de derrota) **[EV]**. Fallback greybox: barra visual + legenda, som mudo.

## 2. Direção

- **Timbre:** ferramenta e material da ação (nunca energia/magia — Pilar P2, GDD §10) **[EV]**.
- **LOCKS:** estalo de interrupção é **um arquivo só**, 0,3 s, reutilizado em todas as canalizações; erro surdo é **um arquivo só**; completa é seca e curta. Nenhuma habilidade ganha jingle próprio.
- **EXCLUDES:** charge-up de energia, whoosh mágico, level-up arpeggio, “fail” cômico de desenho, qualquer som que sugira poder sobrenatural.

## 3. Entregáveis (lista fechada)

**Esqueleto (5 arquivos):**

| # | Arquivo | Duração | Tipo |
|---|---|---|---|
| S1 | `hab_cast_generico.ogg` (camada-material por arquétipo) | 0,15–0,30 s | mono |
| S2 | `hab_canaliza_loop.ogg` (× arquétipo que canaliza) | 1,5–3,0 s | loop estéreo/mono conforme fonte |
| S3 | `hab_completa_seca.ogg` (fecho por arquétipo) | 0,15–0,35 s | mono |
| S4 | `hab_interrompida_estalo.ogg` | **0,30 s exatos** | mono |
| S5 | `hab_erro_surdo.ogg` | 0,15–0,25 s | mono |

**Arquétipos (6 famílias, pools mínimos):** impacto (batida seca+pó), escudo (contato composto/tábua), armadilha (clique+disparo), vapor/sabotagem (vapor+metal), escambo (moedas na mão — reusa 142), papel (reusa 145). Cada família: cast 2 variantes, canaliza (se aplicável) 1 loop, completa 2 variantes.

**Mapeamento das 24 habilidades (GDD §10):**

| Função/slot | Habilidade nomeada | Arquétipo | Canaliza? (execução §10) |
|---|---|---|---|
| Intelectual Q | Discurso Inspirador | papel/voz de gesto (cast curto) | não — 0,2 s |
| Intelectual W | Propaganda | papel (145) | não — 0,5 s |
| Intelectual E | Análise Materialista | impacto seco (marca) | não — 0,3 s |
| Intelectual R | Plano Mestre | papel + leitura (prancheta) | **sim — 3 s** |
| Artesão Q | Construir Barricada | martelo (143) | **sim — 1,5 s** |
| Artesão W | Oficina de Campo | martelo leve + fecho (143) | **sim — 2 s** |
| Artesão E | Armadilha Improvisada | armadilha | não — 1 s (monta, sem loop) |
| Artesão R | Sabotagem Estrutural | vapor/sabotagem | **sim — 4 s** |
| Agitador Q | Ato de Vandalismo | impacto | não — 0,2 s |
| Agitador W | Fuga pelas Sombras | roupa/sombra (141) | não — 0,3 s |
| Agitador E | Espalhar Rumores | papel/sussurro (145) | não — 0,5 s |
| Agitador R | Greve Geral | impacto coletivo → silêncio (148) | não — 0,5 s |
| Camponês Q | Coleta Eficiente | coleta (142) | não — ativa 0,2 s |
| Camponês W | Ferramentas Agrícolas | impacto ferramenta (troca de postura) | não — 0,2 s |
| Camponês E | Resiliência | (passiva: sem som de uso) | passiva |
| Camponês R | A Revolta | impacto + passos de milícia | **sim — 1 s** |
| Guerreiro Q | Ataque Forte | impacto | não — 0,4 s |
| Guerreiro W | Escudo de Milícia | escudo | não — 0,3 s |
| Guerreiro E | Carga de Piquete | impacto + deslocamento (141) | não — 0,5 s |
| Guerreiro R | Linha de Defesa | escudo fileira (estacas) | **sim — 1 s** |
| Mercantil Q | Escambo | escambo/moedas (142) | não — 0,5 s |
| Mercantil W | Estabelecer Rotas Comerciais | escambo + tábua (143) | **sim — 2 s** |
| Mercantil E | Monopólio Local | escambo/moedas (142) | não — 1 s |
| Mercantil R | Boicote Geral | escambo cortado → alarme distante (148) | **sim — 1,5 s** |

Total de arquivos novos estimados: 5 (esqueleto) + ~6 famílias × 4–5 ≈ **29–35**, fora os reusos de 141/142/143/145. Passivas (Resiliência) não ganham cast — som de uso quebraria a legibilidade.

## 4. Especificações técnicas

- **Formato:** OGG Vorbis; cast/completa/estalo/erro mono 96–128 kbps; loops de canalização estéreo 128–160 kbps quando a fonte é ambiente (síntese §5). `.ogg` padrão do `AudioLoader` 0.20.1 **[EV]** https://docs.rs/bevy_audio/0.20.1/bevy_audio/struct.AudioLoader.html .
- **Loop:** apenas S2 por arquétipo canalizante, via `PlaybackSettings::LOOP` **[EV]** https://docs.rs/bevy_audio/0.20.1/bevy_audio/ . Habilidades imediatas **não** têm camada de canalização.
- **Duração do estalo:** 0,30 s (±0,02 s de tolerância de edição, com silêncio aparado) — critério canônico do GDD §13.4 **[EV]**.
- **Loudness:** pico ≤ −1 dBTP; estalo propositalmente seco e curto (não normalizar p/ “alto”); loops com fade de 100–200 ms nas bordas (implementação/mixagem = `audio-design`).
- **Legendas-modelo (síntese §5.2, pt-BR):** `[estalo — habilidade interrompida]`, `[ferramenta em uso — canalizando]`, `[erro — sem Fôlego]` por arquétipo nomeado.

## 5. Caminho de produção

1. Esqueleto primeiro: gravar/compilar S4/S5 (gravação própria de estalo mecânico real — gravador de campo ou microfone próximo; cessão FOSS) antes de qualquer família.
2. Famílias por reuso: impacto/escudo/armadilha de Kenney Impact (130, CC0 **[EV]** https://kenney.nl/assets/impact-sounds ); escambo de 142; papel de 145; martelo de 143.
3. Vapor/sabotagem: gravação própria ou pool CC0 por som **[NV item]** — nenhum item Freesound específico foi reaberto nesta onda p/ vapor; abrir página + badge antes de baixar. BBC fora.
4. Cada reutilização referencia o ID dono (142/143/145) no manifesto — nunca duplicar arquivo com hash divergente.
5. Greybox: barra visual + legenda muda até cada família passar no QA.

## 6. Licença e proveniência (ação obrigatória)

- Kenney Impact CC0 **[EV]** (https://kenney.nl/support confirma CC0 sem atribuição obrigatória).
- Reusos 142/143/145 carregam suas próprias fichas (140); este briefing não cria segunda proveniência p/ o mesmo arquivo.
- Gravações próprias (estalo, vapor, escudo de tábuas): cessão FOSS registrada. Itens não reabertos = **[NV]**.
- 99Sounds/Sonniss: referência de timbre apenas — redistribuição isolada vedada **[EV]** (140 §6); BBC fora expressamente.

## 7. Acessibilidade e localização

- Toda transição cast/canaliza/completa/interrompida/erro tem legenda pt-BR equivalente (§4) + redundância visual (barra de canalização, quebra vermelha em 0,8 s — GDD §12.3) **[EV]**.
- Interrompida é distinguível **sem** áudio: barra some + mensagem “Canalização interrompida” por 1,5 s (GDD §12.3). Com áudio: estalo + mesma mensagem.
- Nenhuma informação só por timbre: arquétipo acompanha ícone da habilidade no HUD.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Estalo medido em 0,28–0,32 s; erro surdo distinto do estalo em teste cego.
- [ ] As 8 canalizantes (Plano Mestre, Barricada, Oficina, Sabotagem, Revolta, Linha de Defesa, Rotas, Boicote) têm loop; as 15 imediatas não têm; Resiliência muda.
- [ ] Interromper no meio de qualquer canalização = estalo + legenda + progresso zerado (sem refund sonoro).
- [ ] Completa seca audível como conclusão (não como erro) nas 6 famílias.
- [ ] Manifesto completo com reusos referenciados (sem cópia divergente).

## 9. Riscos, alternativas e pendências [NV]

- Escudo “físico” (não bolha de energia — síntese §4) exige gravação de tábuas/composto; pool genérico de jogo pode soar mágico — se soar, regrava **[NV pool]**.
- Vapor de sabotagem CC0 item a item **[NV]**; fallback = gravação própria de válvula.
- Espacialização/fades são spike de `audio-design`; este briefing fixa arquivos e durações, não a mixagem.
