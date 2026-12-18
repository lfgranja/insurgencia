# Painéis e botões 9-slice — margens de corte (briefings 013/014/016/017/022)

Gerados por `tools/originals/ui/gen_paineis.py` (PIL, determinístico) a partir dos
tokens do tema padrão em `assets/core/ui/tokens.json`. Sem texto embutido nas
imagens (rótulo é `Text` vivo do cliente — WCAG 1.4.5). Foco = contorno duplo
(`foco` + `foco-duplo`), forma além da cor; desabilitado = dessaturado + cadeado
desenhado. Alturas idênticas entre estados (256×128 nos botões).

## Margens 9-slice (left, right, top, bottom) em pixels do PNG

| Arquivo (família) | Tamanho | Margens L/R/T/B | Notas |
|---|---|---|---|
| `painel.png`, `painel-alerta.png`, `fundo-modal.png` | 256×256 | 48/48/48/48 | cantos/raio preservados; `fundo-modal` sem borda (alfa 70% sobre o mundo) |
| `painel-recursos.png` | 256×384 | 48/48/48/48 | moldura do painel 017 (3 sulcos de linha) |
| `botao-{primario,secundario,destrutivo}-{normal,hover,foco,pressionado,desabilitado}.png` | 256×128 | 48/48/32/32 | 15 peças; foco com contorno duplo externo+interno |
| `slot-qwer.png`, `slot-ult.png` | 256×256 | 64/64/64/64 | molduras 014; `slot-ult` com cunha de selo no canto superior direito |
| `barra-canalizacao*.png`, `barra-rachadura.png` | 512×128 | 64/64/32/32 | trilho + 10 segmentos; variantes vazia (0), exemplo (3) e cheia (10) |
| `legenda-{opaco,60,transparente}.png` | 512×128 | 48/48/32/32 | 3 prefigurações de fundo do esqueleto 022 |

Uso no cliente (decisão pendente, spike do briefing 013 §4): modo 9-slice do
`bevy_ui` 0.20.1 **[NV]** até confirmação; alternativa comprovada = montar a
borda com 9 `ImageNode`s ou `BackgroundColor`+`BorderColor`+`Outline`. As
margens acima valem para qualquer um dos três caminhos.

Licenças: originais do projeto (MIT — ver `tools/originals/manifest-fragments/013-024.json`).
