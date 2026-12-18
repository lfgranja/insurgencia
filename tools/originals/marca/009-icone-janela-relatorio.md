# 009 — Relatório: ícone de app/janela (mecanismo na Bevy 0.20.1)

> Verificação em fontes primárias em 12/12/2026. **[EV]** = visto na fonte ·
> **[NV]** = não verificado. Nenhum mecanismo é prometido além do provado abaixo.

## Pergunta 1 — `bevy_window` 0.20.1: `Window` tem campo de ícone?

**NÃO (provado).** A página docs.rs de `bevy_window 0.20.1`
(https://docs.rs/bevy_window/0.20.1/bevy_window/struct.Window.html) **[EV]**
lista os 40 campos públicos de `Window` — `present_mode`, `mode`, `position`,
`resolution`, `title`, `name`, `composite_alpha_mode`, `resize_constraints`,
`resizable`, `enabled_buttons`, `decorations`, `transparent`, `focused`,
`window_level`, `canvas`, `fit_canvas_to_parent`,
`prevent_default_event_handling`, `internal`, `ime_*`, `window_theme`, `visible`,
`skip_taskbar`, `clip_children`, `desired_maximum_frame_latency`, `recognize_*`,
`movable_by_window_background`, `fullsize_content_view`, `has_shadow`,
`titlebar_*`, `borderless_game`, `prefers_*` — e **nenhum campo de ícone/imagem
de janela**. Logo, "`window.icon = …`" **não existe** na 0.20.1 pinada; afirmar o
contrário seria erro.

## Pergunta 2 — Alternativa na camada winit (fonte primária, versão pinada)?

Versão pinada no workspace: `Cargo.lock` → `winit 0.30.13` + `bevy_winit 0.20.1`
**[EV local]**. Em docs.rs `winit 0.30.13`:

- `Window::set_window_icon(&self, Option<Icon>)` existe — "Sets the window icon.
  On Windows and X11, this is typically the small icon in the top-left corner of
  the titlebar." Plataforma: **iOS/Android/Web/Wayland/macOS/Orbital:
  Unsupported**; Windows define `ICON_SMALL` (base 16×16, recomendado múltiplo
  p/ escala); X11 sem diretriz universal de tamanho **[EV]**
  (https://docs.rs/winit/0.30.13/winit/window/struct.Window.html).
- `WindowAttributes` tem campo `window_icon: Option<Icon>` e método builder
  `with_window_icon(...)` (mesma semântica de plataforma) **[EV]**
  (https://docs.rs/winit/0.30.13/winit/window/struct.WindowAttributes.html).

**O que isto NÃO prova:** o caminho Bevy → janela winit na 0.20.1 (ex.: recurso/
sistema do `bevy_winit` que exponha o `winit::Window` para chamar
`set_window_icon`) **não foi lido nem testado** neste passe — permanece **[NV]**
até spike em ID próprio de implementação (briefing 009 §5.3), que também deve
capturar evidência em SO real (mitigado/modo `--minimizado`). Wayland, pelo
texto do winit, **não suporta** ícone de janela em runtime: nesses compositores
o ícone só pode vir do empacotamento (`.desktop`/atalho — faixa 240–254).

## Veredito binário

| Afirmação | Estado |
|---|---|
| `bevy_window::Window` 0.20.1 tem campo de ícone | **FALSO** [EV docs.rs] |
| winit 0.30.13 (pinada) tem API de ícone de janela | **VERDADEIRO** [EV docs.rs] — Windows/X11; Wayland/macOS não suportados [EV] |
| Bevy 0.20.1 expõe caminho suportado p/ essa API sem spike | **[NV]** — não afirmar, não implementar por chute |

## Entregáveis visuais (sem promessa de mecanismo)

`assets/core/ui/app/`: `icon-app-512.png`, `icon-app-1024.png` (quadrados opacos,
fundo grafite `#23272B` token 001, símbolo reverso centrado a 80% — cantos
alpha=255 medidos), `icon-app.ico` (16/32/48/64/128/256, entradas conferidas via
PIL), `icon-app.icns` (**gerado via PIL**: entradas 16@2x…512@2x reportadas pelo
plugin; validade em macOS real = **[NV]**).

Máscara arredondada prévia: **não aplicada, de propósito** — o briefing 009 §2
(trava do desenho) manda fornecer o quadrado inteiro sem máscara prévia, porque
o sistema aplica a própria máscara de cantos **[EV Apple HIG]**
(https://developer.apple.com/design/human-interface-guidelines/app-icons.md).
Pré-arredondar com Pillow cortaria cantos que o SO mascara de novo e poderia
truncar marca em plataformas sem máscara. O condicional "se PIL permitir sem
cortar" foi avaliado e **rejeitado por esta razão registrada**, não por limitação
da ferramenta.

Contraste do selo: símbolo reverso sobre grafite ≥3:1 gráfico p/ todas as massas
(medido no script do 001: 5,07–12,89:1) **[EV local]**.
