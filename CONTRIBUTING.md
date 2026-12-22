# Contribuindo com o Insurgência

Insurgência é um framework de MOBA open-source em pt-BR, licenciado sob MIT (`LICENSE`). Obrigado pelo interesse: este guia descreve o processo que o repositório realmente usa.

## Antes de começar

- Leia o design canônico: `docs/GDD - Insurgência.md`. Regras de jogo só existem lá; números de combate no código são `[HIPÓTESE]`/protótipo, não cânone.
- A arquitetura vigente está no `AGENTS.md` da raiz (Rust: `crates/sim` é o núcleo determinístico, `crates/servidor` transporta, `crates/cliente` é o cliente Bevy).
- Dúvida de conduta: a governança da comunidade está no GDD §15 (princípios e anticaptura em §15.7; escopo de MVP em §15.9). Ainda não há fundação formal nem código de conduta publicado.

## Idioma

- Nomes, comentários, docs e mensagens de erro de código: **pt-BR**.
- Commits: Conventional Commits **em pt-BR** (`feat(cliente): ...`, `fix(sim): ...`).
- Títulos de PR: `tipo(escopo): descrição` - o escopo segue o histórico do repositório (em pt-BR, ex.: `docs(rede)`), a descrição em inglês. Corpo de PR e de issue: **inglês**, didático, com URLs explícitas quando o leitor precisa agir.

## Fluxo de branch

- A branch de integração é `dev`; `main` recebe promoções feitas pelos mantenedores.
- Abra seu PR contra `dev` - nunca contra `main`.
- Não faça force-push em branch compartilhada, não apague branch de outra pessoa e não relaxe checks para obter verde.

## Desenvolvimento guiado por spec (SDD)

Trabalho funcional nasce de uma spec em `specs/NNN-slug/` (o número é o maior prefixo em `origin/dev` + 1; buracos na sequência são normais):

1. `intake -> research -> problem -> concept -> decision` em `.specify/assessments/<slug>/`; só um `decision.md` com `Veredito: go` libera o specify.
2. `spec.md`, `plan.md`, `checklists/`, `tasks.md`, `analyze.md`, `converge.md`.
3. `analyze` é somente leitura; `converge` é append-only (nunca renumere, apague ou reordene).

Correções triviais com escopo óbvio podem ir direto ao PR, declarando o desvio.

## Gate antes do PR

```bash
cargo fmt --all        # o gate roda fmt por ÚLTIMO
./verify.sh            # check -> clippy -> nextest -> fmt; autoritativo
```

- Nunca edite policy, baseline, timeout ou proteção para obter verde; um gate vermelho bloqueia o PR.
- Evidência: nada é "verde" sem comando + saída. Use `[EV]` (observado), `[NV]` (não observado) e `[INF]` (inferência) com honestidade.

## Commits e DCO

Todo commit carrega o sign-off do DCO:

```bash
git commit -s -m "feat(sim): descreve a mudanca"
bash scripts/dco-check.sh   # confere o Signed-off-by do último commit
```

Use paths explícitos no `git add` (nunca `git add -A`/`.`).

## Pull requests

- Título em inglês conventional; corpo em inglês com os cinco headings exatos: `Context`, `What changed`, `How it was tested`, `Risks, limitations and rollback`, `Issues addressed by this PR`.
- PRs que mudam UI/UX levam screenshots reais antes/depois, versionados em `docs/evidencias/<ciclo>/`.
- O merge exige CI verde no head exato, roteiro executado com evidência e uma revisão independente (ACR).

## Módulos de conteúdo

Um Módulo é um diretório com `module.json` e as regras do jogo (ver GDD §14.2 e `modulos/exemplo`). O servidor carrega com `--modulo DIR` e confere o hash do conteúdo; hoje o `content_hash` é recalculado à mão (`sha256sum`).

## Governança

O projeto segue os princípios do GDD §15 (comités, Ostrom, fediverso). Decisões de escopo do MVP ficam em `docs/GDD - Insurgência.md` §19. Este documento não cria política nova: ele descreve a prática vigente.
