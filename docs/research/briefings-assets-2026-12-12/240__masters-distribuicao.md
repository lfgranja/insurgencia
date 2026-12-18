# 240 — Masters de distribuição (fontes únicas para derivar todos os canais)

| Campo | Valor |
|---|---|
| ID / arquivo | 240__masters-distribuicao |
| Asset (pt-BR) | Masters de distribuição: logo vetorial, símbolo, key art limpa, screenshots mestres rotulados, fact sheet-fonte |
| Categoria | distribuição |
| Onda de criação | bloco 240–254 (§10 da síntese) |
| Prioridade | P1 |
| Depende de | 002 (logo/marca), 183 (key art hero), 220 (capturas in-engine) |
| Bloqueia | 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 251, 252, 253 (todos os derivados) |
| Impacto no jogador | identidade (consistência logo/key art em toda superfície pública) |
| Esforço estimado | M — é composição/exportação a partir de 002+183+220, sem fonte nova |
| Estado no repo hoje | ausente (só `icon.svg` legado do Godot, a aposentar — síntese §0.2/§8.4) |

## 1. Objetivo e papel no jogo

Fonte única de verdade visual para loja/comunidade/press kit: todo derivado (240–254)
nasce destes masters, nunca de recriação avulsa. Sem eles, cada canal inventa uma marca
e a identidade fragmenta. Não é asset de runtime (cliente ≤100 MB não inclui masters —
síntese §11.3).

## 2. Direção (visual/sonora/de conteúdo)

- **LOCKS:** logo e símbolo exatamente como travados em 002 (cor/mono/reverso são
  renderizações do mesmo SVG mestre, não redesenhos); paleta e silhueta low-poly
  facetado de 183; nome do jogo só em pt-BR "Insurgência" no lettering de 002.
- **EXCLUDES:** texto gerado por modelo de IA (síntese §8: texto nunca em modelo de
  imagem; logo nunca por IA); magia/aura/efeito fantástico (Pilar II); marca real;
  estereótipo; qualquer screenshot que não seja gameplay real capturado in-engine.

## 3. Entregáveis (lista fechada)

1. `logo-cor.svg` + `logo-mono.svg` + `logo-reverso.svg` (mestres 002, copiados p/ masters) e PNG 2048 de cada.
2. `simbolo-512.png` (símbolo isolado, legível a 32 px) + `simbolo-32.png` (teste).
3. `key-art-limpa-3840.png` (sem texto, de 183) + variante ampla `key-art-hero-3840x1240.png` (recorte p/ Library Hero, ver 242).
4. `screenshots-mestres/shot-01..08.png` (≥1920×1080, de 220) + `rotulos.json` (legenda PT/EN por shot: sistema mostrado, ilha, comandos visíveis).
5. `fact-sheet-fonte.md` (título, premissa em 1 frase, 6 fatos, plataformas, licença FOSS, contatos) + PDF/PNG 1 pág. derivados em 250.

## 4. Especificações técnicas

| Item | Especificação | Fonte |
|---|---|---|
| Logo SVG | SVG mestre, PNG exportado 2048 px largura | projeto 002/síntese §8.4 |
| Key art limpa | ≥3840 px largura, sem texto (obrigatório p/ Steam Library Hero) | [EV] https://partner.steamgames.com/doc/store/assets/libraryassets |
| Screenshots | mínimo 1920×1080, 16:9, gameplay real | [EV] https://partner.steamgames.com/doc/store/assets/standard |
| Fact sheet | PDF + PNG A4/letter 1 pág. | projeto (§10) |
| Tamanhos finais por canal | ver 241–249, um briefing por canal | — |

Regras Steam que governam os masters: cápsulas base só arte + nome + subtítulo oficial
[EV] https://partner.steamgames.com/doc/store/assets/rules; tamanhos pré-ago/2024
obsoletos ("Old dimensions are no longer accepted")
[EV] https://partner.steamgames.com/doc/store/assets

## 5. Caminho de produção

1. Importar 002 (SVG), 183 (key art), 220 (capturas) — conferir hashes/licenças no manifesto.
2. Compor em Krita/Inkscape (autoria original/FOSS): recortes, não redesenho.
3. Exportar PNGs mestres + `rotulos.json`; registrar no manifesto (§11 da síntese).
4. Greybox vs. final: derivação a partir de placeholder = provisório até 002/183/220 finais.

## 6. Licença e proveniência (ação obrigatória)

Manifesto por arquivo (`id, caminho, licenca_spdx, fonte_url, autor, data_aquisicao,
sha256, bytes, restricoes`) + snapshot datado da licença em `LICENSES/` (§11 da
síntese). Masters derivados de 183 comissionado: cessão escrita FOSS arquivada
(obrigatória). Créditos de qualquer fonte CC BY preservados no repo + página de
créditos. Pendência: cessão de 183 [NV] até existir.

## 7. Acessibilidade e localização

- `og:image:alt`/alt-text por imagem no manifesto; screenshots com legenda PT/EN em `rotulos.json` (nunca só cor p/ identificar sistema).
- Nome do jogo com glifo Ê conferido em Oswald/Anton (003–007/fontes OFL); eixo EN = só rótulo, logotipo não traduz.
- Contraste logo × fundos testado nos 3 modos (cor/mono/reverso).

## 8. QA — critérios de aceitação (checáveis)

- [ ] Cada master tem linha no manifesto + sha256 confere.
- [ ] Key art limpa: zero texto pixelado (inspeção visual + recorte 3840×1240 confere).
- [ ] Símbolo legível a 32 px (contact sheet 512→32).
- [ ] ≥5 screenshots ≥1920×1080 gameplay real, nenhum concept/cinematic como screenshot (§4 Steam).
- [ ] Nenhum derivado 241–254 existe fora deste pacote de masters.

## 9. Riscos, alternativas e pendências [NV]

- 183 atrasado ⇒ masters bloqueados (fallback: frame in-engine de 220 como key art provisória, marcada provisória).
- Extensão/formato exato aceito nos templates Valve por canal: revalidar no painel Steamworks no upload [NV].
- Cessão FOSS de 183/002-artista [NV].
