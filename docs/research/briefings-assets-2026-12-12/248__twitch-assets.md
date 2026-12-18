# 248 — Twitch: perfil, banner, offline e painéis do canal

| Campo | Valor |
|---|---|
| ID / arquivo | 248__twitch-assets |
| Asset (pt-BR) | Foto de perfil, banner, imagem offline e painéis do canal Twitch |
| Categoria | distribuição |
| Onda de criação | bloco 240–254 (§10 da síntese) |
| Prioridade | P2 (P1 só com canal de lives/devlog ativo) |
| Depende de | 002 (logo), 183 (key art), 240 (masters); overlays de live = 220–239/160–166 |
| Bloqueia | 254 |
| Impacto no jogador | identidade/imersão em transmissões e VODs |
| Esforço estimado | S — derivados de 240; dependente de rotina de lives existir |
| Estado no repo hoje | ausente; canal = [NV] |

## 1. Objetivo e papel no jogo

Identidade do canal de devlog/ligas: perfil em chat/diretório, banner em destaque,
tela offline entre transmissões e painéis sob o player (links FOSS/regras).

## 2. Direção (visual/sonora/de conteúdo)

- **LOCKS:** símbolo de 002 no perfil; key art de 183 no banner/offline; gameplay real nas telas de live.
- **EXCLUDES:** overlay que cubra HUD essencial do jogo em live; texto de IA; patrocínio/marca real sem contrato.

## 3. Entregáveis (lista fechada)

1. `twitch-profile-256x256.jpg` — foto de perfil (alvo §10; oficial [NV] painel).
2. `twitch-banner-1200x480.png` — banner do canal (alvo §10; oficial [NV] painel).
3. `twitch-offline-1920x1080.png` — imagem offline (frame de 220 + logo de 002; dimensão [NV], síntese §13.10).
4. `twitch-panels/painel-01..04.png` — painéis sob o vídeo (jogo/FOSS, ligas=251, regras da comunidade, créditos) — tamanho [NV] painel.

## 4. Especificações técnicas

| Item | Especificação | Fonte |
|---|---|---|
| Perfil/banner | alvos do projeto 256² / 1200×480 (§10) | [NV] — artigo oficial existe no sitemap da ajuda, mas corpo é JS e não expôs px na verificação; **revalidar no painel** |
| Offline/painéis | dimensão não publicada na doc acessível | [NV] (§13.10 da síntese) |
| Artigo oficial | "Creator profile setup" (existe no sitemap oficial em 12/12/2026) | [EV existência] https://help.twitch.tv/s/article/creator-profile-setup?language=en_US · sitemap https://help.twitch.tv/s/sitemap.xml |

Não copiar px de blog/tutorial como fato.

## 5. Caminho de produção

1. Perfil/offline/banner: derivados de 240 em Krita (offline a partir de frame de 220).
2. Painéis: texto vetorial Inkscape (PT-BR) sobre fundo de 183; links conferidos na data.
3. Overlays de live (webcam/alertas): fora daqui — 220–239 (vídeo) e 160–166 (áudio stream-safe).

## 6. Licença e proveniência (ação obrigatória)

Manifesto §11; cessão FOSS de 183; música de live só com kit stream-safe verificado
por faixa (síntese §13.7 [NV]). Snapshot datado do artigo oficial/sitemap.

## 7. Acessibilidade e localização

- Offline com texto essencial também no título/descrição do canal (imagem não é único canal).
- Painéis com contraste ≥4,5:1; sem flash/animação piscante nas telas.
- PT-BR nos painéis; termos de chat MOBA glossados na 1ª ocorrência.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Perfil/banner/offline/painéis conferidos no preview real do canal (desktop+mobile).
- [ ] Painéis: links abrem destino correto; texto legível sem zoom.
- [ ] Overlay de live não cobre slots Q/W/E/R nem contador de sincronia (teste em stream privada).

## 9. Riscos, alternativas e pendências [NV]

- Todas as dimensões: [NV] painel Twitch (doc não expôs px na verificação).
- Sem rotina de lives, manter pacote pronto e não abrir canal.
- Música em live sem licença por faixa = risco de mute/Content-ID: usar só stems verificados.
