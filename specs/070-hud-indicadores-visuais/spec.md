# Especificação 070 — HUD base e indicadores visuais

**ID do feature:** `070-hud-indicadores-visuais`
**Origem:** assess `hud-indicadores-visuais` com `Verdict: go` (Option A) — R1 citado em `.specify/assessments/hud-indicadores-visuais/decision.md`.
**Âncora SDD:** `070-hud-indicadores-visuais` em `.specify/feature.json`.
**Clarify (R3):** 0 esclarecimentos; defaults: objetivo próximo = interagível não concluído mais próximo (alavanca da sequência corrente, ponto de coleta, nó não convertido, PNJ ativo); prompts derivados das validações já existentes no espelho.

## 1. Intentos (FR/T)

- **FR-070-1 (T001):** a cena representa os elementos de jogo do espelho com geometria procedural: PNJs (visíveis só se ativos), súditos, nós (cor distinta se convertidos), alavancas do desafio corrente, ponto de coleta, barreiras, pontes e armadilhas ativas — spawns/sync derivados de `Simulacao(Mundo)`, sem estado novo no núcleo.
- **FR-070-2 (T002):** prompt contextual por alcance: ao estar ao alcance de validação de uma interação (alavanca ≤2 m, ponto de coleta, nó ≤ alcance já validado pelo respectivo sistema), a HUD exibe a tecla/ação correspondente; fora de alcance, nenhum prompt.
- **FR-070-3 (T003):** indicador de objetivo: direção cardeal (N/NE/L/SE/S/SO/O/NO) + distância (m, 1 casa) do interagível não concluído mais próximo, na HUD.
- **FR-070-4 (T004):** painel reorganizado em blocos legíveis: estado do jogador (vida/fôlego como barras textuais com máximo, recursos), progresso (canalização em medidor, janela de sincronia como medidor quando aberta) e seção de debug separada (hash, limites, contadores crus) ao final. Lógica de apresentação (prompt, objetivo, barras, blocos) na lib pura com testes unitários.

## 2. Regras

- Geometria procedural do pipeline atual (builders de malha sem textura); nenhum asset externo novo.
- Indicadores são leitura do espelho: somem/aparecem com o estado (PNJ inativo some; barreira removida na simulação some da cena; nó convertido muda de cor).
- Sem mudança no núcleo/simulação, no servidor headless ou no protocolo; `hash_estado` inalterado.
- Acessibilidade (GDD §12): estado nunca depende só de cor — marcadores têm forma/posição e o painel mantém texto numérico junto às barras.

## 3. Critérios de aceitação

- Captura de tela real do cliente mostra os elementos acima distinguíveis (sem depender do painel de texto para localizá-los).
- Testes unitários da lib cobrem: escolha do objetivo mais próximo (desempate determinístico), direção cardeal nos 8 setores, limiares de prompt por alcance, barras (0, parcial, cheio, >máximo clamp), e a montagem dos blocos do painel.
- Interagir continua idêntico: suíte existente verde sem alteração de expectativas do núcleo.

## 4. Fronteiras (herdadas do decide)

- Minimapa/mapa M: DEFER · Ícones externos: AVOID · Ocultar avatar na Fuga: DEFER · Câmera que segue avatar: fora · Gamepad/toque: fora.
- Sem sistema de visão/torres; marcadores são estado do espelho, não revelação.

## 5. Verificação

- `./verify.sh` verde; roteiro com captura real (antes/depois pareado: base `origin/dev` × head do ciclo, mesmos parâmetros de janela) em `validations/hud-indicadores-visuais/`; passo visual não automatizável registrado com venue declarada (Anexo B).
