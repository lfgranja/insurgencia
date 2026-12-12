# Análise 070 — HUD base e indicadores visuais (pré-implementação, read-only)

**Modo:** análise read-only (11) sobre o código de `origin/dev` (`fa7d06b`) na worktree do ciclo.

## Matriz fase → presente/ausente → desbloqueante

| Fase | Artefato | Estado |
|---|---|---|
| assess completo (intake/research/problem/concept/decision) | `.specify/assessments/hud-indicadores-visuais/` | presente; `Verdict: go` (Option A) |
| 06 specify / 07 clarify / 08 plan / 09 checklist / 10 tasks | `spec.md`, `plan.md`, `checklists/quality.md`, `tasks.md` | presente |
| 11 analyze | este arquivo | presente |
| 11b R6 | — | **não executável** (sem adaptador; BF-007), nunca simulado |
| 12 implement | — | próxima fase |
| 13 converge / 27 validate / 26 release | ausentes até a evidência, com captura antes/depois | — |

## Consistência spec × código (lido do disco)

- **Conversão única de coordenadas:** o avatar usa pixels do `JogadorLocal` (`sincronizar_avatar` copia x/-y); o espelho está em metros e `sincronizar_sim` converte via `metros_para_pixels`. Marcadores novos usam exatamente essa conversão a partir de `entidade.posicao` (metros) — nenhum fator novo.
- **Limitação pré-existente registrada (fora de escopo):** `PNJS_INICIAIS` do cliente usa valores em escala de pixels semeados como metros no espelho; marcadores de PNJ seguirão a posição do espelho pela conversão uniforme e podem ficar fora do enquadramento atual. Corrigir a semeadura é mudança de estado do espelho fora desta entrega (registrar no converge como limitação conhecida, não corrigir aqui).
- **Spawns atuais:** `configurar` cria terreno/ilhas/avatar/alvo antes de montar o `Mundo`; os marcadores do espelho entram **depois** da semeadura, ainda em `configurar`, lendo as coleções já semeadas — nenhum sistema de Startup novo.
- **Dinâmicos (barreiras/pontes/armadilhas):** reconciliação por conjunto de ids num recurso `Marcadores` (`BTreeMap<u64, Entity>` por tipo): a cada frame compara chaves do espelho com o mapa — spawna faltantes (meshes/materiais via `Assets` do sistema), despawna removidos. Contagens são pequenas (máx. por jogador da simulação); custo aceitável e sem estado novo no núcleo.
- **Estáticos (PNJs/súditos/nós/alavancas/ponto):** spawn único em `configurar` com componente marcador tipado por entidade com `id`; sistema de sincronia por tipo: `Transform` da posição convertida por frame; PNJ inativo → entidade oculta (`Visibility::Hidden`); nó/súdito convertido → cor do material (handle único por entidade trocado via `Assets<StandardMaterial>`).
- **Painel:** `DadosHud` ganha `prompt: String`, `objetivo: String`, e as barras são montadas em `coletar_dados_hud` via helpers da lib; `texto_hud` reorganiza em blocos ([Estado]/[Progresso]/[Debug]) mantendo todos os valores atuais (nenhum campo removido — compatibilidade com quem lê o painel).
- **Lib pura:** novos helpers em `crates/cliente/src/lib.rs` (sem Bevy): `objetivo_mais_proximo` (desempate por distância depois menor id), `direcao_caridal` (8 setores, 0°=Norte no plano da simulação), `prompt_interacao` (prioridade alavanca > ponto > nó; limiares 2,0 m / 1,0 m / 2,0 m como constantes de apresentação espelhando as validações existentes), `barra_texto` ASCII (`#`/`-`, clamp 0..=1, largura parametrizada) — ASCII evita risco de glifo ausente (precedente 029).

## Desenho final

- Lib: 4 helpers + testes unitários (setores nos limites, desempate, limiares exatos, clamps de barra incl. NaN/negativo/além de 1).
- Binário: componentes marcador tipados por entidade; `criar_marcadores_estaticos` em `configurar` (pós-semeadura); recurso `MarcadoresDinamicos` + `sincronizar_marcadores` (estáticos: transform/cor/visibilidade; dinâmicos: reconciliação de ids) na cadeia `Update` após `sincronizar_avatar`; `coletar_dados_hud` computa objetivo/prompt/barras via lib a partir do espelho; `texto_hud` em blocos.
- Núcleo/servidor: zero mudança (`hash_estado` e suíte do sim intactos são critério).

## Riscos

- **Legibilidade/enquadramento reais** só se provam com captura (antes/depois pareados, mesmos parâmetros): é passo do roteiro, com venue declarada; se a captura reprovar, o ciclo registra a limitação em vez de expandir escopo (câmera/minimapa continuam fora).
- **Custo/frame:** reconciliação por frame sobre mapas pequenos é O(n) com n pequeno; o painel mantém a reconstrução atual (não otimizar fora do escopo).
- **Glifos:** barras/prompt em ASCII + português sem acento nos rótulos novos quando aplicável (a fonte Noto já cobre acentos desde 036, mas ASCII é o piso seguro).
