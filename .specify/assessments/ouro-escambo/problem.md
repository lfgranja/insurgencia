# Define (problem) — ouro-escambo

- **Slug**: ouro-escambo
- **Created**: 2026-12-18
- **Inputs**: GDD §10.7/§11; intake/research deste assessment; estado do `sim` (28 ações, sem Ouro, Aliança 0/4).
- **Problem Statement**: a última função do Módulo base (Aliança Mercantil) não pode existir porque o recurso que ela toda usa (Ouro) não está no modelo; sem Ouro, quatro habilidades canônicas ficam bloqueadas e o Delta do Comércio não tem loop econômico.
- **Users&Stakeholders**: jogadores (solo e futuros multiplayer), mantenedores do `sim`, Módulos que alteram taxas de câmbio.
- **Goals**: Ouro como reserva de time determinística e hasheada; uma fonte protótipo (abate de PNJ); Escambo com as duas variantes canônicas e recusas tipadas.
- **Non-Goals**: itens/loja (Oficina de Campo), renda passiva, monopólio/boicote/rotas, Ouro por coleta (sem número canônico), rede.
- **Success Metrics+baseline**: baseline = 28 ações, 305 testes; alvo = 30 ações, hash cobrindo Ouro, testes novos verdes, gate completo verde.
- **Cost of Inaction**: Aliança Mercantil permanece 0/4 e toda a economia do GDD fica sem alicerce.
- **Open Questions**: Ouro por abate de PNJ é a equiparação certa (12)? Reserva única de time é suficiente? (ambas registradas como hipótese no plano)
