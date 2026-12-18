# 063 — VFX de invisibilidade-sombra (agachar + alpha Mask 0,15 + sombra desligada)

> Briefing de asset — Insurgência. TODAS as seções (template `_TEMPLATE-briefing.md`).
> Base: síntese §4 + GDD §4.2/§13.4. **[EV]** visto ao vivo 12/12/2026 · **[NV]** não verificado.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 063__vfx-invisibilidade-sombra |
| Asset (pt-BR) | VFX de fuga pelas sombras — corpo agachado, quase transparente, sem sombra projetada |
| Categoria | vfx |
| Onda de criação | bloco 055–066 |
| Prioridade | P1 |
| Depende de | clipe `crouch_walk` (030–035) · prop de cobertura/estrutura (040–051) · spike de transparência 0.20.1 |
| Bloqueia | leitura honesta do esconderijo (o jogador precisa saber quando está "sumido") |
| Impacto no jogador | legibilidade de gameplay (estado oculto × visível) + acessibilidade |
| Esforço estimado | S — troca de material por estado (`AlphaMode::Mask`) sobre a malha existente |
| Estado no repo hoje | ausente **[EV local, síntese §0.2]** |

## 1. Objetivo e papel no jogo

Fuga é **comportamento corporal**, não poder: agachar junto a uma estrutura, ficar quase
invisível e **sem sombra** enquanto a cobertura durar. Liga: comando `fuga_pelas_sombras`
(**[EV sim `origin/dev`]**; nível mínimo 2, sem destino **[EV sim]**) e GDD §10.4 (Fuga pelas
Sombras do Agitador, 3s/5s na síntese §4 **[EV como proposta da síntese]**). Sem isto: steath
invisível para o próprio jogador. Fallback: agachar + fade simples do material.

## 2. Direção

Silhueta agachada colada à estrutura; material com `alpha_mode: Mask(0.15)` (síntese §4) —
abaixo do corte = some, acima = aparece (comportamento **[EV Bevy]**, §5); sombra desligada
junto. Sem contorno brilhante, sem tremulação "fantasma".
LOCKS: o próprio jogador **sempre** se vê (auto-alpha maior ou contorno de HUD).
EXCLUDES: capa de invisibilidade rodada, partículas de sombra subindo, olho dourado de "detecção".

## 3. Entregáveis (lista fechada)

1. `vfx/sombra/mask_015` — material Mask(0,15) p/ o avatar em fuga (troca instantânea, sem fade longo).
2. `vfx/sombra/sem_sombra` — sombra projetada desligada enquanto Mask ativo.
3. `vfx/sombra/marcador_proprio` — contorno/ícone só-para-si (HUD) indicando "oculto" ao portador.
4. `vfx/sombra/auto_alpha` — alpha do próprio avatar 0,45 (legível p/ quem foge) **[proposta, NV]**.

## 4. Especificações técnicas

- Bevy 0.20.1 **[EV síntese §0.3]**; nenhum emissor de partículas (VFX = material+pose).
- Emissor: **nenhum** — estado de material sobre a malha do rig (mesh, não billboard).
- Vida/movimento: segue o clipe `crouch_walk` (agachar/andar baixo); entrada/saída com fade ≤150ms.
- Orçamento: **0 partículas; 1 troca de material/avatar [NV custo — trivial, medir no spike]**.
- Afirmação técnica **[EV Bevy]**: `Mask(f)` aparece quando o alpha passa do corte e some abaixo;
  transparência não afeta a sombra do objeto (por isso a sombra exige desligamento separado —
  comportamento documentado no exemplo, §5).

## 5. Caminho de produção

1. Clonar material do avatar com `AlphaMode::Mask(0.15)`; alternar com o estado do espelho.
2. Desligar sombra projetada no mesmo tick; marcador próprio só no cliente local.
3. Testar contra fundo claro/escuro (legibilidade do auto-alpha) em engine.

Bevy oficial **[EV]**: transparency_3d (`Mask`/`Blend`, nota "transparency has no effect on shadows") —
https://github.com/bevyengine/bevy/blob/main/examples/3d/transparency_3d.rs

## 6. Licença e proveniência

Original (material em código) → manifesto §11 síntese. Sem Hanabi, sem download.
Hanabi (não usado aqui): MIT OR Apache-2.0 **[EV]** https://raw.githubusercontent.com/djeedai/bevy_hanabi/main/Cargo.toml — adoção **[NV spike 005]**, não aplicável a este efeito.

## 7. Acessibilidade e localização

Legenda equivalente: `[oculto — nas sombras]` no HUD próprio + ícone de olho riscado **no painel do
jogador** (nunca como aura no mundo). Modo "alto contraste": auto-alpha 0,7 + contorno grosso.
Daltonismo: estado por pose+ícone, não por cor. Reduzir movimento: sem fade (troca seca).
pt-BR: glossar "alpha (opacidade)" na 1ª ocorrência se for ao material final.

## 8. QA — critérios de aceitação

- [ ] Mask(0,15): avatar some p/ terceiros e continua legível p/ si (auto_alpha) em captura nativa.
- [ ] Sombra desligada junto; nenhuma sombra duplicada vazando no chão.
- [ ] 0 partículas emitidas (contador do spike = 0) **[NV até spike]**.
- [ ] Saída da cobertura restaura material/sombra no mesmo tick do espelho.
- [ ] Nenhuma partícula de "sombra mágica" em nenhuma captura (§2).

## 9. Riscos, alternativas e pendências [NV]

- Corte Mask com MSAA/fundo pode serrilhar **[NV]** → testar `AlphaToCoverage` como alternativa **[EV Bevy]**.
- Duração 3s/5s **[NV GDD×sim]** → VFX segue o estado, não o número.
- IA/guarda "vê" o fugitivo? Decisão de gameplay fora deste briefing **[NV]**.
