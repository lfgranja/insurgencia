# Analyze (144) — read-only

- **A1 [BAIXO]**: `modulos/base/regras.cfg` mantém `required_players = 3`; o motor Rust não lê esse arquivo. Produção=3 permanece documentada e não executada; a divergência está declarada nos docs do `sim` e na spec.
- **A2 [BAIXO]**: `hash_estado` cobre o estado de sincronia; cenários com ≥2 sinais passam a iniciar o desafio e mudam transições/hashes (comportamento observável esperado). Não há sha256 literal dourado em testes; CLI usa hash dinâmico.
- **A3 [BAIXO]**: mídias e specs históricas (060/108/109, `docs/media/sincronia-rede`, `gas-escalonado-rede`) registram o limiar 3; ficam como registro append-only e não são reescritas.
- **A4 [BAIXO]**: capturas exigem cópia descartável headless fora do repo (`~/.cache/cap144`) porque o HUD só aparece com janela/conclusão/falha de sincronia; evidência real será registrada em `docs/evidencias/ciclo-144-sincronia-mvp/evidence.md` (`[EV]` após execução).
- Nenhum CRITICAL/HIGH.
