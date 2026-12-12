# Evidence — mapa-escala (074)

Head: `feature/074-mapa-escala` (base `origin/dev` @ `aa4f929`). Selos:
`[EV]` comando+saída observados; `[NV]` não verificado ao vivo.

| Passo | Comando/ação | Saída observada | Resultado | Captura |
|---|---|---|---|---|
| P1 | Bisect em cópia descartável headless (variantes: sem borda, sem UiTransform, sem NoMapa, sem rótulo, sem segmentos, Visible explícito) + amostragem de pixels | Fill ausente em todas exceto **Visible explícito nos nós (0 → 1003 pixels da cor esperada)**; sync escreve cor opaca correta (`Srgba{0.124,0.384,0.570,1}`) e `ComputedNode` assenta 72×72 — causa: visibilidade herdada de filhos nascidos sob raiz `Hidden` não se recupera ao abrir | PASS `[EV]` diagnóstico | `docs/evidencias/ciclo-074-mapa/README.md` §causa-raiz |
| P2 | Fix: `alternar_paineis` alterna nós/arestas/segmentos/anel junto com a raiz; captura headless do mapa aberto | Nós com fill+rótulos+arestas+anel dourado legíveis; pixel central (32,98,145) = cor esperada com fator 0,62 | PASS `[EV]` | `depois-mapa.png` |
| P3 | Estado inicial (mapa fechado) | Sem vazamento de conteúdo do mapa (filhos alternam junto ao fechar) | PASS `[EV]` por inspeção do toggle + captura 800 (mapa fechado não vaza nós) | `depois-inicial-800.png` |
| P4 | Viewport 800×600 (captura headless 800×600) | Sobreposições painel×minimapa/feed/slots visíveis apesar dos clamps | FAIL documentado (limitação conhecida, fora do aceite) | `depois-inicial-800.png` |
| P5 | Comando `construir_barreira` legítimo (destino = posição do jogador, nível 5, materiais 50, PNJs inativos, realimentado a cada 5 frames) | Engaja e conclui: log `construcao=Some((0.0,-2.36))` (marcos 15/30), texto `Construindo: ---------- 2/45` na captura; conclui em 45 ticks e o re-feed a reinicia (None no marco 60 = pós-conclusão; auto-cancel do sim exige ponto≠posição ou materiais<20). Antes: `AcaoBloqueada` por nível (nv1) e destino≠posição sem efeito | PASS engajamento/conclusão `[EV]` log+texto; `[NV]` barra 3D | `depois-canal.png` |
| P6 | `./verify.sh` no head + gates Python | `ALL STAGES OK` (237 testes no head pré-docs); 5 gates Python PASS | PASS `[EV]` local; CI remoto `[NV]` até observação no PR | PR (URL no relatório) |

## §venue

Todas as capturas deste ciclo são **headless sem janela**: cópia
descartável com Winit desabilitado + `ScheduleRunnerPlugin` + câmera 2D
para render target + `Screenshot::image`, com `DISPLAY`/`WAYLAND_DISPLAY`
removidos do ambiente (log sem “Creating new window”). O caminho Xvfb
foi abandonado neste ciclo porque o present-mode do Bevy 0.20.1 falha
sem DRI3 naquele ambiente (`Fallback system failed to choose present
mode`, Vulkan e GL). Nenhum gancho de captura foi versionado; o método
está descrito no README de evidências para reprodução.
