# Research — ouro-escambo

- **Slug**: ouro-escambo
- **Created**: 2026-12-18
- **Confidence**: high (regras de Ouro e Escambo são canônicas; só os números marcados são hipótese)
- **Users&Demand**: jogadores da Aliança Mercantil e do Delta do Comércio; o Ouro destrava Oficina de Campo, Monopólio Local, Rotas Comerciais e Boicote Geral.
- **Prior Art**: o próprio projeto já filtrou a Aliança em vários assessments por "sem Ouro" (`plano-mestre`, `a-revolta`, `discurso-inspirador`, `linha-defesa`); o GDD §11 define Ouro e suas fontes (abate de jogador 12, Súdito inimigo 12, interceptação 2).
- **Market**: n/a (projeto FOSS local).
- **Data&Constraints**: determinismo (`BTreeMap`, inteiros), hash canônico cobre todo estado, `sim` é arquivo único, ações são tokens de `ACOES_PERMITIDAS`, servidor valida a lista e exige destino por padrão.
- **Evidence Against**: o GDD não fixa quantos ticks de recarga (8 s é do texto de §10.7: "recarga: 8 s" — na verdade fixa!), nem Fôlego de 10 (hipótese minha? o GDD diz "Custo: 10 Fôlego" para Escambo) — os valores do GDD §10.7 são 10 Fôlego, 0,5 s de execução, 3 m, 8 s de recarga. A equivalência PNJ↔Súdito é a única adaptação.
- **Gaps**: base de Ouro por coleta (GDD §10.5 menciona +25% de Ouro em coleta) não especificada numericamente; itens/loja (Oficina) ausentes; múltiplas equipes econômicas não modeladas.
- **Sources**: `docs/GDD - Insurgência.md` §10.5, §10.7, §11 (linha ~474); `ROADMAP.md`; assessments citados.
