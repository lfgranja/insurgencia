# 155 — Ambientes (loop): Delta, Ilha Central e Embarque

## Cabeçalho obrigatório

| Campo | Valor |
|---|---|
| ID / arquivo | 155__ambiente-loop-delta-central-embarque |
| Asset (pt-BR) | Beds do Delta do Comércio, da Ilha Central e do Embarque |
| Categoria | áudio |
| Onda de criação | bloco 140–157 (áudio) |
| Prioridade | P0 (Delta) / P1 (Central, Embarque) |
| Depende de | 151 (murmúrio = camada 2 do Delta), 157 |
| Bloqueia | 156 (linhas do Delta/silêncio de conversão), cerimônia final audível |
| Impacto no jogador | identidade das 3 rotas + clímax · legibilidade (silêncio pós-Propaganda) |
| Esforço estimado | L — três beds; Delta pede componente original pântano-BR |
| Estado no repo hoje | ausente |

## 1. Objetivo e papel no jogo

Três *stems A* (síntese §6: "room tone Floresta/Cidade/Industrial/Delta/Central
+ embarque"): **Delta** = água rasa + madeira de pontes + vozes de negociação
(GDD §13.3), com o silêncio da Propaganda como evento ("silêncio quando a
Propaganda converte súditos"); **Central** = espaço neutro de gesso [HIPÓTESE
GDD §13.3] que recebe a cor da equipe no clímax; **Embarque** = cais/convés de
partida da tela de embarque (6 cartas, síntese §7.3). Ausentes: Delta perde sua
assinatura mais citada no GDD e o clímax soa igual a qualquer ilha.

## 2. Direção

- **Delta:** verde-pântano/barro/azul de água rasa (§13.3 [HIPÓTESE]) em som —
  água mexida, tábuas, festas de negociação ao longe. Máx. 2 camadas: 1 = água/
  pântano BR (original, ver §5); 2 = murmúrio de 151.
- **Central:** neutro e respirável, quase room tone de salão/pátio de gesso,
  com eco curto — nada de coro/música de vitória (GDD §13.4; autogestão é
  descrito como camadas das ilhas + aplauso contido, síntese §5.1, via 156).
- **Embarque:** cais simples — água batendo em madeira, cordas, gulls distantes
  esparsos; sem apito de navio-turbo nem sino de estação.
LOCKS: silêncio de conversão é automação de ganho (157), não bed separado;
nenhuma camada melódica em nenhum dos três.
EXCLUDES: pântano com crocodilo/selva de filme, coro angelical na Central,
buzina de transatlântico, vozes estrangeiras como "negociação neutra" (151).

## 3. Entregáveis (lista fechada)

| Arquivo | Conteúdo | Duração |
|---|---|---|
| `ambiente_delta_manha.ogg` | camadas 1+2 (loop) | 45–60 s |
| `ambiente_delta_manha_camada1_pantano.ogg` | stem água/pântano BR | 45–60 s |
| `ambiente_delta_manha_camada2_murmuro.ogg` | stem = murmúrio de 151 | 45–60 s |
| `ambiente_delta_noite.ogg` | variante noite (água + grilos distantes + camada 2 reduzida) | 45–60 s |
| `ambiente_central_dia.ogg` | pátio de gesso, eco curto (loop) | 45–60 s |
| `ambiente_central_noite.ogg` | idem, variante noite | 45–60 s |
| `ambiente_embarque_cais.ogg` | cais de madeira/água (loop, tela de embarque) | 45–60 s |
| `ambiente_embarque_cais_camada2_cordas.ogg` | stem cordas/mastros rangendo ao longe | 45–60 s |

Stems da Central/Embarque ficam como arquivo único quando a camada 2 não se
justificar — mas o teto de 2 camadas vale para os três.

## 4. Especificações técnicas

- **OGG Vorbis estéreo 128–160 kbps**, loops 45–60 s, pico ≤ −1 dBTP (síntese §5).
- Delta "bed original pântano BR; componentes CC0" (síntese §5.1): camada 1 é
  produção original (gravação de campo ou montagem de componentes CC0), não um
  único item de banco — registrar cada componente no manifesto.
- Central/Embarque por curadoria CC0/CC BY item a item (FAQ: selo por som;
  CC0 permite qualquer uso sem pedir permissão) [EV] https://freesound.org/help/faq/
- Medição: 157 (`ebur128`/`loudnorm`) [EV] https://ffmpeg.org/ffmpeg-filters.html
- [NV] Itens CC0 específicos para os três beds: nenhum verificado item a item
  nesta onda.

## 5. Caminho de produção

1. **Delta camada 1 (original):** sessão curta de campo em água rasa BR ou
   montagem documentada de componentes CC0 (água, madeira molhada, insetos
   distantes) com cessão/plano de 151 onde houver voz — aqui não há voz.
   Custo como risco [NV valor], sem preço neste briefing.
2. **Delta camada 2:** saída direta de 151 (não copiar arquivo avulso).
3. **Central/Embarque:** curadoria CC0; manifesto antes da cópia; costura de
   loop 45–60 s; Central exige eco curto — preferir espaço real a reverb
   artificial pesada.
4. Masters WAV fora do pacote; stems separados entregues como na tabela.
5. Greybox: beds CC0 provisórios até a camada original do Delta existir.

## 6. Licença e proveniência (ação obrigatória)

- CC0/CC BY por item; CC BY-NC fora (síntese §5). Componentes do Delta listados
  individualmente no manifesto §11.1 (cada um com URL/licença/hash).
- Camada original do Delta: autoria do projeto, licença CC0/CC BY declarada no
  manifesto; cessões de terceiros (se houver) arquivadas em `LICENSES/`.
- [NV] Licenças dos itens candidatos até verificação na página.

## 7. Acessibilidade e localização

- Silêncio pós-conversão e chegada à Central têm legenda em 156 — o bed em
  silêncio nunca remove informação (GDD §12.4).
- Embarque (tela) sem informação só-sonora: nome da ilha sempre em texto (UI).

## 8. QA — critérios de aceitação

- [ ] Três loops sem costura audível; ≤2 camadas simultâneas em cada bed.
- [ ] Delta: nenhuma fala inteligível na camada 1; camada 2 = 151 aprovado.
- [ ] Central audivelmente "vazia" sob o bed — aplauso/celebração de 156 fica
      por cima sem clipar (teste com evento de autogestão simulado).
- [ ] TPK ≤ −1 dBTP em todos (`ebur128 peak=true`, 157); manifesto completo.

## 9. Riscos, alternativas e pendências [NV]

- **Delta original exige campo/tempo:** fallback = montagem CC0 completa
  marcada `estado: greybox->final` só após audição de que não soa "biblioteca".
- Central/Embarque são P1: podem atrasar sem bloquear o MVP — registrar como
  `planejado` no manifesto em vez de encher com bed errado.
- Fauna/aaves estrangeiras nos componentes CC0: audição crítica [NV] pode
  rejeitar itens; manter camada de aves sempre mínima e removível.
