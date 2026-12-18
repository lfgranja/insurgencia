# 189 — Folhas visuais: Súditos e segurança

| Campo | Valor |
|---|---|
| ID / arquivo | 189__folhas-visuais-suditos-seguranca |
| Asset (pt-BR) | Folhas de turnaround (frente/3-4/costas + paleta/props) de Súditos e guardas |
| Categoria | 2d |
| Onda de criação | bloco 178–189 |
| Prioridade | P2 |
| Depende de (IDs) | rig/silhuetas 030–079 (RI-HUM-01, funções); 186 (retratos casam); 185 (closes) |
| Bloqueia (IDs) | modelagem final de PNJs (120–131); passadas de roupa/props |
| Impacto no jogador | indireto — consistência silhueta/paleta dos PNJs em cena |
| Esforço estimado | M — 5 folhas (3 Súditos + guarda + policial) em pintura digital |
| Estado no repo hoje | ausente (PNJs só greybox procedural, sem folha) |

## 1. Objetivo e papel no jogo

Síntese §8.3: "Turnarounds Súdito/segurança — silhueta+paleta (P2)". Folhas de referência 2D
(frente, três-quartos, costas, detalhes de roupa/prop, paleta com códigos) p/ modelar os PNJs da
síntese §2.4 sobre o rig RI-HUM-01: Súdito Trabalhador (P0), Súdito Propagandista (P1), Súdito
Miliciano (P1), Guardas da ilha 4→8 (P0/P1), Policial (P1). São o par de referência dos retratos
186 (mesma roupa, vista de busto). Ligações GDD: §13.5 (função material, sem estereótipo),
§8.2–8.3 (forças de segurança por ilha). Sem folhas: modelagem direto no 3D sem alvo de silhueta;
fallback = silhuetas-cubo atuais.

## 2. Direção (visual/sonora/de conteúdo)

Turnaround limpo em fundo neutro de ateliê, mesma escala de figura entre vistas; paleta por
entidade com código hex na folha (anotação separada do PNG de referência). Segurança =
padronizado/serial (uniforme grafite, colete liso, escudo de composto liso, insígnia
**geométrica genérica sem marca real** — síntese §2.3); Súditos = gasto/manual (colete
utilitário gasto, ferramenta manual, escudo de tábuas no Miliciano). Cor de equipe = faixa/peça
geométrica, nunca pele/aura (§2.3).

**LOCKS:** silhueta e props de cada folha = síntese §2.4; mesmas roupas nos retratos 186;
insígnia genérica inventada, sem semelhança com corporação/polícia real.
**EXCLUDES:** texto/logo por IA nas roupas (números de série são camada de anotação vetorial,
se entrarem); pessoa real como modelo sem cessão; estereótipo étnico/religioso/de gênero;
militarismo decorativo (GDD §5.3 — guarda é sistema, não ícone heróico).

### Prompt-brief completo — rascunho de folha SEM texto

> **ROLE/PURPOSE:** rascunho de folha de personagem (turnaround) p/ referência de modelagem.
> **SUBJECT:** Súdito Trabalhador genérico — vista de frente, três-quartos e costas em fila,
> roupas de trabalho gastas, alforje de materiais na cintura.
> **VIEW:** ortográfica de ateliê, três vistas lado a lado, mesma altura.
> **ART DIRECTION:** pintura plana de referência, paleta dessaturada, contorno limpo, sem
> sombreamento dramático.
> **GAME-SCALE READ:** silhueta legível a 64 px de altura; prop-assinatura a 128 px.
> **TECHNICAL OUTPUT:** 3:1 com as três vistas, fundo liso claro.
> **LOCKS:** mesma figura/roupa nas 3 vistas, escala constante.
> **EXCLUDE:** **texto, letras, números, logo, insígnia real, marca d'água, assinatura**,
> rosto de pessoa identificável, pose de ação, cenário, moldura de apresentação.

## 3. Entregáveis (lista fechada)

5 folhas PNG 2048×1024 (referência fora do cliente) + anotação em camada separada (paleta hex,
notas de modelagem). Entidades (síntese §2.4, tris-alvo do modelo 3D entre parênteses):

| # | Folha | Vistas/props | Tris-alvo (3D) | `alt_text` |
|---|---|---|---|---|
| 1 | Súdito Trabalhador | frente/3-4/costas; alforje, ferramenta manual | ≤2.500 | "Folha do Súdito Trabalhador: três vistas com colete gasto e alforje de materiais na cintura." |
| 2 | Súdito Propagandista | idem; alforje de panfletos (folhas COM-1 178 em miniatura) | ≤2.500 | "…Propagandista com alforje cheio de panfletos, faixa da Comuna trocável no braço." |
| 3 | Súdito Miliciano | idem; escudo-piquete menor de tábuas | ≤2.800 | "…Miliciano com escudo-piquete de tábuas menor que o do Guerreiro." |
| 4 | Guarda da ilha | idem; uniforme padronizado, escudo+apito, rádio | ≤4.500 | "…Guarda com uniforme grafite padronizado, escudo liso, apito e rádio no ombro." |
| 5 | Policial | idem; variante de patrulha do guarda | 2.900–4.200 | "…Policial em variante de patrulha, insígnia geométrica genérica no peito." |

## 4. Especificações técnicas

Referência (manifesto `tipo: referencia`; não embarca). Alturas normalizadas 1,55–1,85 m do
RI-HUM-01 (síntese §2.1) indicadas na folha; sockets `Tool_L/R, Back, Belt_L/R, Headwear`
marcados em anotação. Paleta com hex amostrado da referência p/ o bloco 170–177 reproduzir.

## 5. Caminho de produção

1. Silhuetas greybox do bloco 030–079 como base de proporção (capturas ortográficas).
2. Rascunho por IA (§2) **sem texto/insígnia** → pintura final em Krita pelo autor da folha.
3. Casamento com retratos 186 (mesma roupa) e closes 185 (material do escudo/ferramenta).
4. Anotações (paleta/sockets/notas) em camada separada no Inkscape; revisão §13.5 (abaixo).
5. Manifesto; arquivar fora do pacote do jogo.

## 6. Licença e proveniência (ação obrigatória)

- Folhas são obra original de referência: autor registrado no manifesto com ferramenta e
  declaração de uso de IA (rascunhos descartados); se encomendadas a terceiro, cessão FOSS nos
  moldes do 182 §6 (CC0-1.0/CC BY 4.0, vedado -SA/-NC/-ND) antes do uso — [NV] até encomenda.
- **Krita** GPLv3 **[EV]** https://invent.kde.org/graphics/krita/-/raw/master/COPYING · free
  software **[EV]** https://www.krita.org/en/features/ ; **Inkscape** (anotações) **[EV]**
  https://inkscape.org/about/license/ · pt-BR https://inkscape.org/pt-br/sobre/licenciamento/
  (arquivos do criador sob sua licença).
- Insígnia: desenho geométrico próprio — nenhuma corporação/polícia real; revisão por asset
  **[NV]** (síntese §2.3). Qualquer fonte nas anotações só OFL: Archivo **[EV]**
  https://raw.githubusercontent.com/google/fonts/main/ofl/archivo/METADATA.pb · Oswald **[EV]**
  https://raw.githubusercontent.com/google/fonts/main/ofl/oswald/METADATA.pb .
- **WPA/Commons**: fotos históricas de trabalhadores/guardas só como moodboard interno, PD por
  arquivo **[EV]** https://commons.wikimedia.org/wiki/Category:Works_Progress_Administration ·
  licença por arquivo **[EV]** https://commons.wikimedia.org/wiki/Commons:Licensing — **não**
  copiar rosto/farda de foto WPA p/ personagem (direito de imagem/histórico ≠ modelo).
- Manifesto §11 da síntese (`tipo: referencia`).

## 7. Acessibilidade e localização

- Folhas são documento de produção; `alt_text` por folha p/ navegação por leitor de tela (§3).
- Silhueta de guarda vs súdito distinguível em monocromo (teste §8) — nunca só por cor de faixa.
- Anotações pt-BR (nomes de entidade/props); glossário de termos do rig na folha.

## 8. QA — critérios de aceitação (checáveis)

- [ ] 5 folhas com 3 vistas em escala constante; props batem com a síntese §2.4.
- [ ] Teste monocromo: 5 silhuetas distintas sem cor (3 revisores).
- [ ] Roupa idêntica à dos retratos 186 (comparação lado a lado arquivada).
- [ ] Zero insígnia real/texto de IA; declaração de IA e licença no manifesto.

## 9. Riscos, alternativas e pendências [NV]

- RI-HUM-01 e silhuetas (030–079) ainda não existem — folhas podem precisar de repasse de
  proporção quando o rig travar **[NV]**.
- Policial com referência Townsfolk CC0 citada na síntese §2.4: testar no Bevy é **[NV]** lá;
  aqui a folha é original, sem importar o modelo.
- P2 assumido: se atrasar, modelagem segue por silhueta greybox + retrato 186 (registrar dívida).
