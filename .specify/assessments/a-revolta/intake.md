# Intake — a-revolta

- **Demanda**: ultimate R do Camponês no GDD §10.5 — A Revolta: invoca uma
  milícia de camponeses (NPCs) que segue o personagem e o defende por
  tempo limitado (3 paramilitares, 200 de vida cada, 12 s; custo 45 Fôlego +
  20 Suprimentos).
- **Consumidor**: jogador solo no cliente Bevy (tecla, slot de HUD com
  recarga) e replay determinístico via CLI do servidor pelo novo token.
- **Evidência**: `equipe` no jogador, cadência de PNJ (`TICKS_ATAQUE_PNJ`)
  e rota única de dano já existem; `Suprimentos` é recurso existente;
  critérios no GDD §10.5 (marcados `[HIPÓTESE]`).
- **Fora do escopo**: deslocamento/seguir de NPCs (o protótipo não move
  PNJs), paramilitares como alvo de ataque, velocidade de ataque, itens/Ouro,
  rede real (assess `rede-real` segue `needs-clarification`).
