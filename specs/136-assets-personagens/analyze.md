# Analyze (136) - read-only

- **A1 [MÉDIO]**: o material padrão do loader deixou de ser limitação - os GLB regenerados (2026-12-23) têm PBR próprio; a base colorida fica só como reforço semântico.
- **A2 [MÉDIO]**: no ângulo top-down da câmera o avatar lê como silhueta curta; os marcadores menores leem como humanoides. Ajuste de escala/rotação é follow-up visual, não bloqueia a aplicação do asset.
- **A3 [BAIXO]**: `target/` compartilhado entre worktrees enganou o fingerprint por mtime (build de 3 s sem recompilar). Regra prática: `touch` nos `.rs` ao alternar worktrees no mesmo target.
- **A4 [BAIXO]**: `criar_marcadores_estaticos` passou de 100 linhas; resolvido com `#[expect(clippy::too_many_lines)]` justificado (spawn declarativo).
- **A5 [ADVISORY]**: 9 das 37 ações continuam sem tecla/HUD no cliente - pré-existente, fora do escopo desta fatia.
- **A6 [BAIXO]**: as 3 animações dos GLB (`idle_teste`/`walk_teste`/`hit_teste`) não são reproduzidas pelo cliente (sem `AnimationPlayer`): os modelos ficam em bind pose. Follow-up registrado, não blocker.
- Nenhum CRITICAL/HIGH.
