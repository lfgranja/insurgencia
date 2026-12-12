# Plano 070 — HUD base e indicadores visuais

**ID:** `070-hud-indicadores-visuais` · **Origem:** assess `hud-indicadores-visuais` Option A (`Verdict: go`).
**Decisão de escopo:** só cliente (`crates/cliente`), zero mudança no núcleo — spikes de desenho ficam no `analyze.md`.

## 1. Entregáveis

- `crates/cliente/src/lib.rs` (puro, testado): `direcao_caridal` (vetor → N/NE/.../NO), `objetivo_mais_proximo` (desempate determinístico), `prompt_interacao` (distâncias/estados → texto ou `None`), `barra_texto` (fração → medidor textual com clamp), constantes de alcance reutilizadas dos sistemas existentes.
- `crates/cliente/src/main.rs`: spawn/sync de marcadores procedurais por entidade do espelho (estáticos: PNJs/súditos/nós/alavancas/ponto; dinâmicos reconciliados por id: barreiras/pontes/armadilhas); cor de nó convertido; painel reorganizado em blocos consumindo os helpers da lib; prompt e objetivo derivados em `coletar_dados_hud`.
- Testes unitários na lib para os helpers; suíte existente intacta.
- Evidência visual: captura antes/depois (mesmos parâmetros) no roteiro de validação; `converge.md`, R4, R7, nota em `STATE.md`.

## 2. Fronteiras e riscos

- **Custo/frame:** a HUD hoje reconstrói o texto inteiro por frame; marcadores devem sincronizar por `Transform`/visibilidade (barato) e o painel manter o padrão atual — medir por inspeção, sem otimização prematura fora do escopo.
- **Legibilidade (wrap/fonte/janela):** [NV] até a captura do roteiro; a captura é critério de aceite, não opcional.
- **Deriva de escopo:** câmera que segue avatar e minimapa ficam explicitamente fora; se a captura mostrar ilegibilidade por enquadramento, registrar como limitação em vez de expandir.
- R6 N/A (BF-007).
