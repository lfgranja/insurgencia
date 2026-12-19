# Converge — 102 Oficina de Campo
- Implementação (2026-12-19): `oficina_de_campo` (34ª ação; W do Artesão, nível 2, 35 Fôlego + 20 Materiais, canalização de 60 ticks, alcance 3 m, recarga 600) cria `Oficina` de 1350 ticks; compras `comprar_bandagem`/`comprar_alavanca`/`comprar_racao` (35ª-37ª) exigem banca aliada a ≤5 m e debitam a reserva do time.
- Itens tier 1 do GDD §11.5: Bandagem cura 150 com cap em `VIDA_MAXIMA` (100 no protótipo), Alavanca dá +10% de dano ao Nó por 1800 ticks, Ração reduz o limiar de resiliência a 5/6 por 1800 ticks.
- Hash cobre bancas, canalização/recarga e buffs; 11 testes novos (274 no total da suíte do sim).
- Gate: `./verify.sh` ALL STAGES OK; 6 gates Python PASS.
