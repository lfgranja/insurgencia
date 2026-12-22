# Research: contribuição e Fase 5 restante (129)

Quatro eixos de leitura em paralelo (subagentes read-only, 2026-12-22), fonte `origin/dev` `ecde14e`:

## Eixo 1 - CONTRIBUTING (governança de comunidade)

- GDD §15: existem comités, princípios de Ostrom e fediverso; DCO **sim**, fundação formal **não** no MVP (§15.9, ~1445-1459).
- Repo: `LICENSE`, `COPYRIGHT.txt`, `docs/adr/002-licenca-mit-nucleo.md`, `scripts/dco-check.sh`, `.specify/memory/constitution.md`; ausentes `CONTRIBUTING*` e `CODE_OF_CONDUCT*`.
- Fatia mínima: `CONTRIBUTING.md` documentando DCO + fluxo SDD + gate + topologia dev/main. Código de conduta com sanções/apelação exige decisão política (GDD §15.7 anticaptura) -> SWE.

## Eixo 2 - Elites semeadas de fábrica

- `Pnj.elite` existe (`sim` 1216) e muda a confusão de rumores (60 vs 120 ticks; GDD 622/627). Seeds atuais fixam `elite: false` (1519, 2285); `modulos/exemplo/personagens.json` vazio.
- O GDD não define quantidade, ilha, PV ou dano de elites: composição canônica seria regra nova -> SWE.

## Eixo 3 - Editor de conteúdo

- `ModuloExterno`/`validar_modulo`/`conferir_modulo` (contratos) e `--modulo` (servidor) existem; o hash de `regras.cfg` é conferido à mão hoje.
- GDD trata Módulos como pacotes de conteúdo (§14.2). A Fase 5 (linha 1597) põe o editor fora do MVP -> SWE.
- Fatia candidata: binário `selar` (recalcula hash/bytes e valida) reusando o contrato.

## Eixo 4 - §16.4 ↔ testes Rust

- Cobertos: 1514, 1515, 1516, 1519-1521, 1525, 1526, 1530, 1531, 1534 (parcial), 1538 (parcial), 1541.
- Lacunas reais: 1524 (redução de 2 jogadores do protótipo), 1534 (bloqueio de passagem), 1535 (Ataque Forte 2x/1,2 s/6 s), 1539/1540 (presença/morte de Artesão e Guerreiro na canalização).
- **Achado**: as lacunas 1535/1539/1540 vêm do modelo Godot do MVP; o código atual tem `atacar_forte` como único ataque (imediato, sem recarga) e vitória por Nós, sem canalização com funções. Fechá-las exige decisão de modelo (aplicar a regra antiga ou registrar a evolução) -> SWE, não invenção.

## Conclusão

Só a fatia de governança (CONTRIBUTING) tem regra canônica suficiente e autorização dentro do MVP; os demais viram decisões pendentes registradas.
