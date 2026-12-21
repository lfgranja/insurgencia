# Concept: fila de comandos (120)

## Opções

- **A (recomendada)**: `FilaComandos` (`Arc<Mutex<VecDeque<(String, Option<(f64,f64)>)>>>`) no crate `rede`, consumida pelo cliente quando presente (substitui o mover padrão); teste com posição final discriminante.
- **B**: canal mpsc; exige dono único e mais tipos.
- **C**: não fazer.

## Recomendação

A: mínima, compartilhável e testável.
