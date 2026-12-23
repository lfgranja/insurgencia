# Reconciliação do revert #302 (2026-12-23)

- O PR #301 (`dev → main`) foi mesclado e revertido por #302 em `main`; o operador confirmou em 2026-12-23 que a reversão foi um **engano**.
- Este merge (`-s ours`) registra `main` (`d30b456`) como ancestral de `dev` **sem reaplicar a reversão**: o conteúdo de `dev` permanece (janela em segundo plano, assets de personagem, idle e documentação).
- Efeito: a promoção #304 (`dev → main`) deixa de conflitar e passa a reaplicar o conteúdo revertido.
- Nenhuma regra, gate ou contrato muda; `main` não é tocado por este PR.
