# Tasks: Aceite §16.4 — captura forjada recusada e ilha neutra (103)

**Input**: `plan.md`, `spec.md` | **Branch**: `103-aceite-captura-forjada`

- [ ] T001 Parametrizar a forja do `ClienteRede` (`forjado: Option<(String, Option<(f64,f64)>)>`, `novo` delega, novo construtor) em `crates/servidor/src/rede.rs`
- [ ] T002 Expor `ServidorRede::ilhas_capturadas()` lendo `Mundo.desafios_alavanca` em `crates/servidor/src/rede.rs`
- [ ] T003 Escrever `captura_forjada_recusada_e_ilha_neutra` em `crates/servidor/tests/rede.rs` cobrindo SC-103-001..004
- [ ] T004 Rodar `cargo nextest run -p insurgencia-servidor --test rede` e verificar os testes existentes sem regressão
- [ ] T005 Rodar `./verify.sh` completo no head do PR (`ALL STAGES OK`)
- [ ] T006 `converge.md` append-only com o resultado real
- [ ] T007 R4: `.specify/validations/aceite-captura-forjada/{validate.md,test-roadmap.md,evidence.md}`
- [ ] T008 R7: `.specify/releases/aceite-captura-forjada/release.md` (SemVer, changelog FR/T, rollback)
