# Validate (R4) — sabotagem-estrutural

**Estado: aprovado com ressalvas.** Aprovado para `release.md` e PR.
Ressalvas: adaptações declaradas da spec (contato a 5 m sem colisão,
dano limitado pelo §6.2, bônus de +25% da marca não implementado,
Materiais só no completion), a cena 3D não composta nas capturas e o
corte horizontal da fileira em janelas estreitas (limitação herdada do
088, medida e não corrigida).

## Conferência contra a spec (FR-089-1..5)

- FR-089-1: token `sabotagem_estrutural` (23→24), destino obrigatório
  no Nó a ≤5 m, custo 45 Fôlego + 30 Materiais, recarga 3000t, nível 6,
  silêncio bloqueia, recusas tipadas incl. `SabotagemEmRecarga` `[EV]`.
- FR-089-2: canalização de 120 ticks com cancelamento por mover, dano,
  silêncio, alvo convertido, morte, saída de alcance ou Materiais
  insuficientes no completion; Materiais preservados no cancelamento
  `[EV]` (ACR do 089).
- FR-089-3: completion debita Materiais, aplica o dano do §6.2
  (compartilhado com `atacar_no`), `inativo_ticks` de 8 s e sinal `[EV]`.
- FR-089-4: tecla `Digit1`, Nó mais próximo em alcance, 11º slot com
  canalização no rótulo, fileira 924px, rótulo do feed `[EV]` (lib).
- FR-089-5: campos no hash, isolados por restauração no teste de hash
  `[EV]`; servidor sem diff em produção, contagem 24/19 `[EV]`.

## Gates desta rodada

- `./verify.sh`: **ALL STAGES OK** (check, clippy `-D warnings`,
  nextest 286 testes, fmt) `[EV local, worktree do ciclo]`.
- 5/5 gates Python PASS, incluindo baseline de converge atualizado `[EV]`.
- Capturas headless antes/depois em `docs/evidencias/ciclo-089-sabotagem/`
  `[EV]` (venue no README).
- CI remoto no head exato do PR é a perna (i) da tríade de merge —
  verde local não a substitui.
