# 079 — Turnarounds e folhas-modelo (070–078 + rigs)

## Cabeçalho obrigatório

| Campo | Valor |
|---|---|
| ID / arquivo | 079__turnarounds-folhas-modelo |
| Asset (pt-BR) | Folhas-modelo (turnarounds) de personagens e rigs |
| Categoria | 2d (referência de produção) |
| Onda de criação | bloco 070–079 |
| Prioridade | P1 |
| Depende de (IDs) | 030, 032, 070–078 |
| Bloqueia (IDs) | — (referência; bloqueia informalmente o refinamento final de 070–078) |
| Impacto no jogador | identidade (consistência entre modelo, retrato 186 e ícone 019) |
| Esforço estimado | M — gabarito único + 9 folhas; renders ortográficos, sem pintura livre nova |
| Estado no repo hoje | ausente (nenhuma folha-modelo; síntese §8.3 lista turnarounds Súdito/segurança como P2) |

## 1. Objetivo e papel no jogo

Folha-modelo é a fonte única de verdade visual dos IDs 030/032/070–078: modelador, retratista (186) e *iconógrafo* (019) desenham da mesma folha. Sem ela, cada função deriva (retrato inventa roupa que o modelo não tem). Não vai ao jogo como textura — é documento de produção em `docs/` (ou `tools/originals/`, fora do pacote — síntese §11.1).

## 2. Direção

Gabarito ortográfico único: frente, perfil, costas e 3/4 dos ombros, com linha de altura (1,55–1,85 m), grade de sockets (Tool/Back/Belt/Headwear) e paleta dessaturada por rota (síntese §8: textura só de apoio). LOCKS: mesma pose-base (A-pose de trabalho sobre RI-HUM-01), mesma luz neutra, mesma escala de figura entre folhas do mesmo corpo. EXCLUDES: sem texto publicitário, sem crista/brasão, sem rosto expressivo (expressões são do spike 035, não da folha); §13.5 impresso como nota de revisão em cada folha.

## 3. Entregáveis (lista fechada)

- `folha_modelo_template` (gabarito: vistas, escala, legenda de sockets/paleta, campos de revisão §13.5);
- folhas individuais (PNG 2048 px na maior dimensão + fonte editável `.blend` ou SVG fora do pacote):
  `folha_ri_hum_01`, `folha_ri_qua_01`, `folha_intelectual` (070), `folha_artesao` (071), `folha_agitador` (072), `folha_campones` (073), `folha_guerreiro` (074), `folha_alianca` (075), `folha_sudito` (076), `folha_guarda` (077), `folha_animal_ameaca` (078);
- cada folha: silhuetas das 4 vistas lado a lado, paleta com amostras nomeadas, lista de peças (roupa/prop/socket) e tris-alvo do ID-fonte.

## 4. Especificações técnicas

- Render ortográfico do GLB aprovado (fonte = malha final, nunca desenho paralelo): **[proposta]** Blender Workbench/EEVEE orto, fundo neutro, mesma câmera para todos os corpos (1,70 m de referência).
- Entrega PNG (≤2048 px) para leitura em docs; fonte fora do pacote (síntese §11.1: `.blend`/SVG em `tools/originals/`). Sem exigência de runtime Bevy.
- Princípio verificado: folha deriva da malha skinned final — malha e folha no mesmo hash de aprovação (manifesto, síntese §11); se a malha mudar, a folha regera.

## 5. Caminho de produção

1. Congelar gabarito a partir do manequim 030 aprovado; 2. para cada ID 070–078, renderizar da malha final nas 4 vistas; 3. anotar paleta/peças/sockets sobre o render (Inkscape/Krita, texto vivo fora da imagem final se for para docs); 4. revisão §13.5 por folha (sem estereótipo, sem marca real, sem "pobreza decorativa"); 5. arquivar fonte + PNG com hash no manifesto. Ordem: começar por 070/071 (validar o gabarito) e depois o restante.

## 6. Licença e proveniência

Folhas derivam de malhas originais do projeto (mesma licença do ID-fonte, manifesto síntese §11) **[NV]** até hashes. Se alguma malha-fonte usar base CC0 (KayKit/Kenney via 031), a folha cita a fonte no rodapé do manifesto — CC0 dispensa crédito, mas a proveniência se registra **[EV]** https://kaylousberg.itch.io/kaykit-character-animations e https://kenney.nl/support . Quaternius: folha de estudo sob QAL não autoriza embarcar a malha **[NV jurídico]** (QAL https://quaternius.com/license.html ).

## 7. Acessibilidade e localização

Folhas são documentos internos: texto em pt-BR (glossário de termos estrangeiros na 1ª ocorrência, template). Versão acessível = mesma informação em texto (tabela de peças/paleta em markdown ao lado de cada PNG), nunca só imagem.

## 8. QA — aceitação

- [ ] 11 folhas + gabarito, todas da malha final (hash conferido);
- [ ] retrato 186 e ícone 019 de cada função conferem com a folha (roupa/prop/paleta) — checklist cruzado;
- [ ] escala: figura 1,70 m ocupa a mesma altura de quadro em todas as folhas de corpo;
- [ ] revisão §13.5 registrada por folha (sem estereótipo/marca/heroificação);
- [ ] texto alternativo/tabela de peças acompanha cada PNG.

## 9. Riscos, alternativas e pendências [NV]

- Risco de a folha virar "arte paralela" divergente da malha: mitigado por render direto do GLB (nada desenhado à mão sobre a silhueta, só anotação).
- **[NV]** retratos 186 ainda não existem (bloco 178–189): a conferência folha↔retrato só fecha quando 186 entregar; até lá, a folha é a trava.
- Síntese §8.3 marca turnarounds como P2 (Súdito/segurança): aqui P1 porque o bloco 070–079 inteiro depende de uma única referência — divergência registrada, não erro de cópia.
