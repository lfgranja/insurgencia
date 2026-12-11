# Plano 068 — Fuga pelas Sombras

**ID do feature:** `068-fuga-pelas-sombras` · **Backlog:** BF-002 (Agitador W, GDD §10.4) · **Decisão:** `.specify/assessments/fuga-pelas-sombras/decision.md` (`Veredito: go`, 324/3125).

## 1. Entregáveis

- `crates/sim/src/lib.rs`: constantes da fuga; campos `invisivel_ticks`/`fuga_recarga_ticks` em `Jogador` (+ serialização no hash e inicialização); token `fuga_pelas_sombras` (19º, sem destino); `nivel_minimo_para_acao` W=2; `validar_fuga_pelas_sombras` + ramo em `validar`; `aplicar_fuga_pelas_sombras` no padrão de `aplicar_escudo`; `avancar_fuga_sombras` na sequência cronometrada; quebra centralizada em `fase_skills` (ação aplicada ≠ fuga zera a invisibilidade).
- `crates/cliente/src/main.rs`: tecla `I` (`solicitar_fuga`) validando no espelho; `Invisível:` na HUD (`DadosHud`); dica em `DICA_TECLAS`.
- Testes: sim (válida 90/150, recusas tipadas, decaimento 1/tick, quebra por ataque, não-quebra por `mover`, determinismo), servidor CLI (aceite sem destino + recusa com coordenadas), contagens da whitelist 18→19.
- Gates/evidência: `.specify/validations/fuga-pelas-sombras/{test-roadmap,evidence,validate}`, `.specify/releases/fuga-pelas-sombras/release.md`, `converge.md` (1ª entrada), nota em `STATE.md`.

## 2. Fronteiras e riscos

- Serializar dois campos novos muda hashes absolutos: atualizar asserts absolutos somente onde a falha observada provar (precedente 067: só contagens).
- Quebra centralizada: cuidar para não quebrar ações cujo “sucesso” é parcial no tick (canalizações em curso não contam como culminação até aplicarem — o gancho é o retorno `true` de `atualizar_monotonicos`, igual ao avanço de monotônicos).
- R6 N/A (constituição v1.2.2; BF-007).
