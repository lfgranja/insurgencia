# 023 — Atlas de sprites de UI

> Briefing de asset (Insurgência, 2026-12-12). Base: síntese §7.2/§11 e GDD §14.1 (tetos). **[EV]** com URL; **[NV]** não verificado.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 023__atlas-sprites-ui |
| Asset (pt-BR) | Atlas de sprites de UI (empacotamento dos PNGs dos briefings 013, 018–021) |
| Categoria | ui / fundação (pipeline) |
| Onda de criação | bloco 010–024 |
| Prioridade | P2 |
| Depende de (IDs) | 013, 018, 019, 020, 021 |
| Bloqueia (IDs) | 207–218 (telas consomem o atlas empacotado) |
| Impacto no jogador | indireto (carregamento e trocas de textura); nenhum visual novo |
| Esforço estimado | S — empacotamento mecânico + layout; o trabalho já foi feito nos IDs de origem |
| Estado no repo hoje | ausente — nenhum PNG de UI, logo nenhum atlas **[EV local]** |

## 1. Objetivo e papel no jogo

Empacotar todos os PNGs de UI dos briefings 013 (tokens), 018 (prompts), 019 (24 habilidades), 020 (recursos/itens/estados) e 021 (marcadores) num único atlas por família de tamanho, com layout de atlas (`TextureAtlasLayout`) consumível pelo `ImageNode::from_atlas_image` do Bevy 0.20.1. Não desenha nada: é logística de arquivo com teto de bytes (síntese §11.3: UI rasterizada ≤1,5 MB por pacote de módulo; ≤5 MB no cliente). Sem o atlas, cada ícone é um arquivo/textura separado — funciona, mas desperdiça orçamento e complica o manifesto. É P2 justamente porque é otimização sobre peças já aprovadas individualmente. Fallback: PNGs individuais dos IDs de origem (estado válido de entrega).

## 2. Direção (visual/sonora/de conteúdo)

- O atlas não tem direção visual própria: preserva pixel a pixel os PNGs de origem (zero recompressão com perda, zero recolor).
- Grade regular por família de tamanho (256² habilidades/itens; 128² recursos/estados/tokens; 64² marcadores/prompts) com *padding* de 4 px de transparência entre células (sem sangramento de borda na minificação).
- LOCKS: célula = índice estável (trocar uma peça não renumera as outras); nome da célula = nome do arquivo de origem; o atlas nunca mistura famílias de tamanho na mesma textura.
- EXCLUDES: atlas único gigante de tamanhos mistos; recompressão que altere alfa; mesclar peças interinas e finais sem o campo `estado` por célula no manifesto.

## 3. Entregáveis (lista fechada)

1. `ui-atlas-256.png` — habilidades (24+1 variante, 019) e itens (5, 020): grade, `TextureAtlasLayout` por grade (células de 256²).
2. `ui-atlas-128.png` — recursos/estados/efeitos (020), tokens do 013 (painéis/botões/controles) e molduras do 014/016 na medida disponível.
3. `ui-atlas-64.png` — marcadores (021) e prompts (018) na medida nativa de exibição.
4. Layouts em código/dados versionados: índice por célula nomeado (`hab-art-q` etc.), grade e padding declarados ao lado do manifesto (nunca só em código compilado sem registro).
5. Relatório de empacotamento: células por atlas, desperdício (área vazia %), bytes por atlas e soma vs. teto da síntese §11.3.
6. Arquivos individuais de origem **permanecem** em `assets/ui/` por pelo menos um ciclo (o atlas é derivado; deletar a fonte é decisão posterior do pipeline 003).

### Estados / foco / alvos

- Não aplicável ao atlas (não é componente interativo); a herança de estados/foco/alvos é dos IDs de origem (013–021).
- Critério de célula: nenhuma peça cortada (padding + alfa conferido célula a célula na grade de contato).

## 4. Especificações técnicas

- Consumo: `ImageNode` com `texture_atlas: Option<TextureAtlas>` e `from_atlas_image(image, atlas)` **[EV]** — https://docs.rs/bevy_ui/0.20.1/bevy_ui/widget/struct.ImageNode.html ; grade uniforme via `TextureAtlasLayout::from_grid` (exemplo da própria documentação da página **[EV]** — mesma URL).
- Formato dos PNGs do atlas: RGBA 8 bits, sem perfil ICC embutido (síntese §11.2 item 9: textura sem ICC), alfa real; KTX2 externo fica fora (decisão da síntese §0.3 para textura de mundo; UI rasterizada entra como PNG no orçamento §11.3).
- Tetos: pacote de módulo ≤25 MB e cliente ≤100 MB (GDD §14.1 via síntese §0.3); fatia de UI 1,5 MB/5 MB (§11.3) — o relatório do item 5 prova o enquadramento.
- Empacotador: ferramenta offline registrada no manifesto (nome+versão); saída determinística (mesma entrada → mesmo atlas, mesma ordem de células) — determinismo é requisito do projeto (AGENTS do repo).

## 5. Caminho de produção

1. Esperar os PNGs finais **ou** interinos aprovados de 013/018/019/020/021 (o atlas aceita `estado=interino` por célula, com troca posterior célula a célula).
2. Empacotar por família de tamanho com padding de 4 px; gerar layouts nomeados.
3. QA de célula (grade de contato sobre xadrez de alfa + redução a 24/16 px) e relatório de bytes.
4. Registrar no manifesto: hash do atlas, hash de cada fonte, ferramenta, células interinas restantes.
5. Greybox: pular este ID (PNGs individuais) — válido até as telas 207+ exigirem o atlas.

## 6. Licença e proveniência (ação obrigatória)

- O atlas **herda** célula a célula a licença da fonte (CC0 do Kenney 018 **[EV]** — https://kenney.nl/support ; CC BY 3.0 por ícone dos interinos do 019/020 **[EV]** — https://game-icons.net/about.html ; ISC do chrome Lucide **[EV]** — https://raw.githubusercontent.com/lucide-icons/lucide/main/LICENSE ; original com cessão FOSS).
- Manifesto: 1 linha por atlas (`licenca_spdx` não pode mentir: registrar `LicenseRef` composto ou manter por-célula — decisão do pipeline 003, nunca um CC0 falso sobre células BY).
- Créditos: a lista por ícone interino continua devida mesmo empacotada (síntese §7.2).

## 7. Acessibilidade e localização

- Neutra por construção (não altera nenhum pixel) — mas o QA inclui o teste de redução/sangramento: peça que sangra para a vizinha na minificação é reprovação do atlas, não do ícone.
- Nenhum texto novo; nomes de célula seguem os IDs de origem (pt-BR nos metadados internos, ASCII nos arquivos).

## 8. QA — critérios de aceitação (checáveis)

- [ ] 3 atlas gerados deterministicamente (re-rodar o empacotador reproduz hashes idênticos).
- [ ] Grade de contato de cada atlas revisada: padding íntegro, sem sangramento a 24/16 px.
- [ ] Relatório de bytes: soma ≤ teto da síntese §11.3 ou desvio justificado; desperdício de área registrado por atlas.
- [ ] Manifesto por célula com `estado` e licença herdada; nenhuma célula interina marcada final.
- [ ] Smoke no cliente: slots 014 e painel 017 renderizando do atlas sem troca visual vs. PNGs individuais (captura comparada).

## 9. Riscos, alternativas e pendências [NV]

- **[NV]** Comportamento de minificação/geração de mipmap de atlas de UI na 0.20.1 pinada — validar no smoke; se sangrar, aumentar padding para 8 px (registrar).
- Risco: renumeração de células quebrar telas — mitigação: índice nomeado estável (§2) desde o primeiro empacotamento.
- Alternativa válida e preferida se o orçamento couber: **não fazer** o atlas (P2) e manter PNGs individuais até as telas 207+ provarem necessidade — este briefing existe para quando o custo aparecer, não como obrigação.
