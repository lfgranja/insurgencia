# Define — ci-repaginacao

## Problema
Todo PR paga o custo integral do gate Rust (~5 min) mesmo quando só mexe em documentação, e não há prova de que a seleção de trabalho não introduza falso-verde.

## Necessidade
Um workflow que sempre dispara, decide os domínios afetados de forma determinística e deixa o job pesado condicional, mantendo **um único agregador com o nome protegido** (`rust`) que falha quando o pesado falha e passa quando ele foi legitimamente pulado.

## Resultado observável
- PR docs-only: job pesado pulado, agregador `rust` verde.
- PR com arquivo shared (`Cargo.toml`/`Cargo.lock`/toolchain/CI/`verify.sh`) ou domínio Rust: run completo.
- PR com vermelho plantado: agregador `rust` **falha**.
- Nomes `gates`/`rust`, proteção e secrets inalterados; baseline e pós-merge/nightly registrados.

## Não-objetivos
- Merge-queue, auto-merge, deploy, alteração de proteção/contextos (Tier 4).
- Seleção fina por teste (só após replay shadow; fora desta fatia).
