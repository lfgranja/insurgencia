# Ciclo 072 — screenshots antes/depois (HUD base sem debug)

Par obrigatório de PR de UI/UX (regra em `AGENTS.md`), produzido sem nenhuma
janela nova no display do operador **após a ordem expressa de parada**
(registrada na evidence §venue). Método: Screenshot API do Bevy
(`Screenshot::primary_window`) sob `xvfb-run -a` (display virtual próprio,
frame 90), em cópias descartáveis do código (antes = `origin/dev` @
`1bb578f` via `git archive`; depois = worktree da feature) com sistemas de
captura temporários **não versionados** — o código do PR não contém nenhum
gancho de captura. Janela 1280×720 (default do cliente).

| Arquivo | O que mostra | sha256 |
|---|---|---|
| `antes.png` | Base `1bb578f`: debug **ligado por padrão** à direita, texto principal sem fundo/largura transbordando embaixo, recursos duplicados (texto ASCII + widget) | `51ff95d63cc3e485a31f32bdeb5e664e7a5c1faabd527185202bda21e07346cc` |
| `depois.png` | Head da feature: **sem debug** ao abrir, painel principal delimitado com fundo e texto quebrando, recursos só no widget (Vida/Fôlego/Materiais/Suprimentos), fontes ≥18px | `d080c0eb9d565cf1c808066cef7f3db49e81e99d931d7485f72f300e727b6088` |
| `depois-sincronia.png` | Janela de sincronia aberta: medidor central `SINCRONIA 2/3` (pips+barra) **e** linha textual coerente (`sinais 2/3 · 119 ticks`) | `4ad9e42a07b56f8138b2d668c648fc1dcb8ead96509e39224bce2ebd9590a121` |
| `depois-escalonada.png` | Entrada escalonada: medidor vermelho `SINCRONIA FALHOU` **e** texto `FALHOU — entrada escalonada (118 ticks); sinalizar agora atrai gás` — canais concordando | `f5bc38e0a0479f526c94921eaecb44f5e39ba8f7dc306e1995436b0f8ad4d7cd` |
| `depois-mapa.png` | Mapa de rotas (M) aberto sobre a tela primária já promovida | `c2625909d4dc89a2b2495408ac7d25ef7af934ca1e1479896250eeb51aa7082b` |

## Limitações honestas (`[NV]`)

- A cena 3D (terreno/ilhas/marcadores) aparece plana/escura nestas capturas
  (renderização sob llvmpipe em build debug, frame 90) — a legibilidade
  provada é a da **UI**, não a dos marcadores convertidos no mundo; a forma
  distinta do convertido está coberta por teste unitário dos helpers puros.
- Estados **falha aplicada** (latch), **canalização ativa/interrompida** e
  viewport **800×600** não foram capturados de forma utilizável (frames
  pretos/idênticos ao inicial descartados; nenhuma recaptura foi tentada
  após a ordem do operador de não abrir janelas). Cobertura desses estados:
  testes puros da linha de sincronia/rótulo + inspeção de código; prova
  visual segue `[NV]` registrada na evidence.
- Originais em `~/.cache/cap072/out/` na máquina do operador (descartáveis);
  esta pasta é a cópia versionada.
