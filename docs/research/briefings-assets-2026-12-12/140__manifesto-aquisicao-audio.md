# 140 — Manifesto de aquisição de áudio (proveniência obrigatória)

| Campo | Valor |
|---|---|
| ID / arquivo | 140__manifesto-aquisicao-audio |
| Asset (pt-BR) | Manifesto de aquisição de áudio + política de proveniência (fundação) |
| Categoria | áudio |
| Onda de criação | bloco 140 |
| Prioridade | P0 (bloqueante de 141–149) |
| Depende de (IDs) | — |
| Bloqueia (IDs) | 141, 142, 143, 144, 145, 146, 147, 148, 149 (nenhum SFX entra sem linha aqui) |
| Impacto no jogador | indireto — protege legibilidade (legendas), distribuição FOSS e forks |
| Esforço estimado | M — desenho de schema + processo + auditoria do estoque vazio |
| Estado no repo hoje | ausente — `assets/` sem áudio; síntese §0.2: categorias de áudio integralmente vazias **[EV local]** |

## 1. Objetivo e papel no jogo

Este briefing não entrega som: entrega a regra que impede que qualquer som entre no pacote sem proveniência verificável. Sem ele, 141–149 viram lista de desejos juridicamente inutilizável. O jogador não o vê; ele sustenta tudo o que ele ouve (GDD §13.4: sonoridade diegética, sem trilha épica) e permite que forks recompiladores recebam as mesmas garantias.

Ligações: síntese §5 (formato de entrega + fontes licenciáveis), §11.1/§11.2 (manifesto + QA fail-closed), §0.4 (política de licenças). Áudio é apresentação do cliente — nunca entra no `sim`/hash determinístico (síntese §6) **[EV]**. Implementação/mixagem (ducking, fades, espacialização) pertence ao skill `audio-design`; proveniência sempre pertence a este manifesto.

## 2. Direção

- **Tom:** jurídico-técnico, fail-closed. Som sem linha completa no manifesto = som fora do pacote, sem exceção por “é só um clique”.
- **LOCKS:** snapshot datado da licença arquivado em `LICENSES/`; hash SHA-256 por arquivo; badge verificado **na página do som** (Freesound) ou na página do detentor (Kenney) — nunca blog, agregador ou memória.
- **EXCLUDES:** BBC Sound Effects expressamente fora (pessoal/educação apenas — síntese §0.4) **[EV]**; previews de agregador; torrents/repacks; sons cuja página não foi reaberta = **[NV]** até confirmação.

## 3. Entregáveis (lista fechada)

1. `assets/manifest.json` — seção áudio (schema §6 abaixo), um objeto por arquivo embarcado.
2. `assets/LICENSES/` — textos integrais/snapshots datados das licenças efetivamente usadas (CC0-1.0 primeiro; CC BY 4.0 só com crédito preservado).
3. `assets/REUSE.toml` — anotações REUSE 3.3 por diretório de áudio **[NV versão exata na implementação]**.
4. Tabela de exclusões datada (fontes rejeitadas + motivo + URL) — ver §6.
5. Roteiro de aquisição passo a passo (busca → abrir página → badge → download → hash → master WAV fora do pacote → OGG derivado).

## 4. Especificações técnicas

- **Formato de entrega (pacote): OGG Vorbis**; master WAV arquivado **fora** do pacote (síntese §0.3/§5) **[EV]**.
- **bevy_audio 0.20.1 [EV]:** `AudioLoader` suporta `.ogg` com a feature `bevy/vorbis` **habilitada por padrão**; `.mp3`/`.flac`/`.wav` exigem features extras (`bevy/mp3`, `bevy/flac`, `bevy/wav` ou `bevy/audio-all-formats`). Fonte: https://docs.rs/bevy_audio/0.20.1/bevy_audio/struct.AudioLoader.html — o cliente atual não declara `default-features=false` (síntese §0.3), logo OGG é o caminho sem tocar em features.
- **Canais/loop/loudness (alvos de projeto, síntese §5/§11.2):** one-shots mono 96–128 kbps; loops estéreo 128–160 kbps; pico ≤ −1 dBTP (verificação `loudnorm`/`ebur128`). Não são limites do engine — são orçamento do pacote (áudio OGG ≤4 MB/módulo, ≤14 MB cliente — síntese §11.3) **[EV síntese]**.
- **Duração/legenda:** todo arquivo do manifesto carrega a legenda equivalente (§7) já no registro — legenda não é metadado opcional posterior.
- **`PlaybackSettings::LOOP` existe na 0.20.1 [EV]:** https://docs.rs/bevy_audio/0.20.1/bevy_audio/ (exemplo oficial com `background_audio.ogg`). Loops de ambiente usarão esse caminho; one-shots não.

## 5. Caminho de produção

1. Buscar candidato **som a som** (nunca zip inteiro sem auditoria arquivo a arquivo).
2. Abrir a página do detentor; confirmar badge/licença; tirar snapshot datado p/ `LICENSES/`.
3. Baixar (tarefa humana/manual nesta onda — nenhum arquivo foi baixado por esta pesquisa) **[EV]**.
4. Hash SHA-256 da origem; registrar no manifesto **antes** da cópia p/ git (ordem fail-closed da síntese §11.2).
5. Edição/limpeza em DAW/editor livre (Audacity — citado no FAQ do Freesound **[EV]**) a partir do master WAV **fora** do pacote; OGG derivado ganha hash+edição novos.
6. Greybox provisório = silêncio/bip procedural em código (sem binário) até o arquivo final passar no QA (§8).

## 6. Licença e proveniência (ação obrigatória)

**Schema mínimo por arquivo** (síntese §11.1, adaptado a áudio): `id, caminho, tipo=audio, estado (greybox/final/planejado), licenca_spdx, fonte_url, autor, data_aquisicao, pagina_verificada_em, sha256_origem, sha256_derivado, bytes, duracao_s, canais (mono/estereo), loop (sim/nao), loudnorm_i_dbTP/dbTP, edicao_descricao, restricoes, legenda_equivalente, verificacao {loudness, em_cliente, aprovado_por}`.

**Fontes aceitas (verificadas ao vivo em 12/12/2026):**

- **Kenney (CC0) [EV]:** suporte declara todos os assets das páginas como domínio público CC0, sem atribuição obrigatória — https://kenney.nl/support. Páginas reabertas: Impact Sounds (130 assets) https://kenney.nl/assets/impact-sounds; Interface Sounds (100) https://kenney.nl/assets/interface-sounds; RPG Audio (50, tags foley/footstep/weapon) https://kenney.nl/assets/rpg-audio; Casino Audio (50, tags chip/card/dice) https://kenney.nl/assets/casino-audio.
- **Freesound por som [EV]:** o FAQ lista exatamente três licenças de upload — CC0, CC BY e CC BY-NC — e a tabela de remixes veda distribuir derivado de CC BY como CC0. Aceitar só **CC0** preferencial; CC BY só com crédito preservado no repo; **CC BY-NC e Sampling+ fora** (síntese §0.4). Fonte: https://freesound.org/help/faq/ . Exemplos com badge confirmado na página (§5 de 141/145): “FOOTSTEP IN GRAVEL”/SamuelGremaud **[EV]**; “Paper”/Breviceps **[EV]**; “Crumpling Paper”/OwlStorm **[EV]**.
- **99Sounds — só referência de timbre, fora do pacote como fonte redistribuível [EV]:** licença permite uso/modificação em projetos pessoais/comerciais, mas **proíbe vender ou redistribuir (mesmo grátis) os arquivos isolados ou como anexo separado** — https://99sounds.org/license/. Como o Insurgência distribui o pacote FOSS, WAV bruto de 99Sounds **não** pode ser versionado; uso admissível = referência de timbre p/ regravação própria, ou incorporação transformada avaliada caso a caso com registro explícito da restrição. Padrão prudente deste manifesto: **tratar 99Sounds como fora do pacote** até decisão escrita em contrário.
- **Sonniss #GameAudioGDC — só referência, idem [EV]:** licença v2.0 (27/08/2026) proíbe distribuir/sub-licenciar os sons como efeitos (modificados ou não, isolados ou em pack/SDK/template) e proíbe treino de IA; permite uso sincronizado em projeto acabado — https://sonniss.com/gdc-bundle-license. Conclusão idêntica: masters fora do repo (`gitignore`+manifesto) e nunca confundir “pode usar no jogo” com “pode redistribuir o arquivo no repositório FOSS”.
- **BBC [EV síntese §0.4]: fora.** Licença pessoal/educação, incompatível com pacote redistribuível.
- **Rejeitados estruturais:** CC BY-SA, qualquer NC/ND, FMA-Limited, assinaturas pagas não transferíveis (síntese §0.4).

**Multilíngue:** buscas executadas em EN (“footsteps gravel CC0”), PT-BR (“sons de passos freesound CC0”) e ES (“pasos madera CC0”) — resultados de busca são pistas; só página aberta vira **[EV]**.

## 7. Acessibilidade e localização

- Campo `legenda_equivalente` obrigatório por arquivo, em pt-BR, ≤2 linhas, com direção+emissor quando houver fonte (WCAG/XAG — síntese §7.3): ex. `[passos em pedra]`, `[estalo — habilidade interrompida]`.
- Termos estrangeiros glossados na 1ª ocorrência no material final (LOCKS do template).
- Desligar o áudio não remove informação (GDD §12.4): cada som do manifesto aponta p/ a redundância visual correspondente (barra, contador, ícone).

## 8. QA — critérios de aceitação (checáveis)

- [ ] Nenhum `.ogg` no pacote sem linha completa no manifesto (script/gate futuro falha fechado).
- [ ] Snapshot de licença datado p/ cada fonte em `LICENSES/`; hashes origem+derivado presentes.
- [ ] `loudnorm`: true-peak ≤ −1 dBTP por arquivo; mono/stereo/duração conferidos contra o registro.
- [ ] Teste com áudio desligado: toda informação sonora tem equivalente visual+legenda (GDD §12.4).
- [ ] Smoke no cliente `--minimizado` tocando um one-shot e um loop (spike de implementação = `audio-design`, fora deste briefing).

## 9. Riscos, alternativas e pendências [NV]

- Freesound exige login p/ download **[EV FAQ]** — fluxo manual por som; não automatizar scraping.
- Arquivos Sonniss/99Sounds item a item sob restrição de redistribuição: **não** prometer “stream-safe”/FOSS sem ficha por arquivo (síntese §13.7) **[NV]**.
- Versão exata do REUSE na implementação **[NV]**; schema final pode ganhar campos no ciclo SDD próprio — este briefing fixa o mínimo, não o teto.
