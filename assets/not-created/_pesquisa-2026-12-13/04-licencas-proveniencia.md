# 04 — Licenças e proveniência de assets (verificação primária, 13/12/2026)

> Subagente de verificação **jurídica primária** para o pacote FOSS público
> redistribuível do Insurgência (Bevy). Acesso ao vivo em **13/12/2026** na
> página do detentor (URL exata por afirmação). Baseline local lida antes:
> `docs/research/2026-12-12-assets-insurgencia.md` **§0.4**, `assets/REUSE.toml`
> e `assets/LICENSES/` (4 arquivos: `CC-BY-4.0.txt`, `CC0-1.0.txt`, `MIT.txt`,
> `OFL-1.1.txt` — **[EV local]**). Nenhum zip foi baixado nesta verificação;
> onde o texto de licença dentro do download não foi lido, está **[NV]**.
> Isto é conferência documental, não parecer jurídico. Critério de aceite =
> §0.4: CC0-1.0 · CC BY 3.0/4.0 com crédito preservado · OFL-1.1 · ISC/MIT/
> Apache-2.0 · obra original com cessão escrita; rejeitar CC BY-SA, `-NC`,
> `-ND`, assinaturas pagas não transferíveis e qualquer licença que vede
> redistribuir os arquivos-fonte do asset no pacote público/forks.

## 0. Resumo de veredictos

| Fonte | Licença ao vivo em 13/12/2026 | Pacote público FOSS redistribuível? |
|---|---|---|
| Kenney | CC0 (página de suporte) | **ACEITÁVEL** |
| KayKit (GitHub) | CC0 nos pacotes gratuitos lidos | **ACEITÁVEL** (tier pago = **[NV]**) |
| Quaternius (kit CC0) | CC0 no painel do kit | **ACEITÁVEL kit a kit, com snapshot** |
| Quaternius (kit QAL) | QAL v1.0 veda redistribuir os assets | **BLOQUEADO** |
| Poly Pizza | licença Creative Commons **por modelo** | **CONDICIONAL** (modelo a modelo) |
| Poly Haven | CC0 | **ACEITÁVEL** |
| ambientCG | CC0 1.0 (inclui previews e arquivos brutos) | **ACEITÁVEL** |
| kkyqr (City Kit) | CC0 1.0 declarado na página itch | **ACEITÁVEL na licença**; eixo editorial IA = **[NV]** |
| Game-Icons.net | CC BY 3.0 por ícone; exceções CC0 por ícone | **CONDICIONAL** (ícone a ícone, com crédito) |
| Lucide | ISC (geral) + MIT (subconjunto Feather) | **ACEITÁVEL** (preservar os dois avisos) |
| Mixamo (Adobe) | uso em produto sim; **distribuição de arquivos brutos não** | **BLOQUEADO** como fonte de arquivo |
| Unity Asset Store | EULA: incorporar/embutir, licença **não transferível** | **BLOQUEADO** como fonte de arquivo |
| Townsfolk (Left It Running) | CC0 declarado; **Full pago + IA declarada** | **BLOQUEADO como embarque** até decisão editorial + snapshot (ver §13) |

## 1. Kenney — CC0 **[EV]**

- Página do detentor: https://kenney.nl/support — *"Yes, all game assets on the
  asset pages are public domain licensed (CC0). You're free to use them, even in
  commercial projects."* *"Attribution is not required"* (mencionar "Kenney" é
  opcional; não usar o logo Kenney separadamente).
- **Veredicto: ACEITÁVEL.** CC0 admite copiar, modificar, redistribuir e
  sublicenciar os GLBs no repo/forks sem crédito; manter mesmo assim linha de
  proveniência no manifesto (autoria, URL, data, hash), como manda §0.4/§11.
  Ressalva: a afirmação cobre os assets das páginas de assets; banner de produto
  pago à venda (§ página) não é o mesmo objeto — **[NV]** qualquer item fora
  dessas páginas. O arquivo de licença incluído no download é **[NV]** nesta
  verificação (sem download).

## 2. KayKit — CC0 nos pacotes gratuitos do GitHub **[EV]**; tiers pagos **[NV]**

- `LICENSE.txt` bruto do repositório oficial (detentor Kay Lousberg):
  https://raw.githubusercontent.com/KayKit-Game-Assets/KayKit-Character-Pack-Adventures-1.0/main/LICENSE.txt
  — *"License: (Creative Commons Zero, CC0)"*; *"This content is free to use in
  personal, educational and commercial projects"*; crédito **não** obrigatório.
- Página das animações: https://kaylousberg.itch.io/kaykit-character-animations
  (via busca da página do detentor) — *"Free for personal and commercial use, no
  attribution required. (CC0 Licensed)"* para o tier **FREE**; pedido informal
  *"please don't resell unmodified copies"*, que **não** é condição de licença
  CC0 (etiqueta, não obrigação jurídica — registrar a tensão, não obedecê-la
  como cláusula).
- **Veredicto: ACEITÁVEL** para os arquivos gratuitos cobertos por esse
  `LICENSE.txt`/declaração CC0. **BLOQUEADO/[NV]** para conteúdo de tiers pagos
  EXTRA/SOURCE acima do gratuito (ex.: `.blend` SOURCE das animações): a
  licença desses arquivos extras não foi lida nesta verificação — não embarcar
  sem snapshot datado da licença daquele download. Sem mudança vs §0.4.

## 3. Quaternius — bifurcação CC0 × QAL, kit a kit **[EV]**

### 3.1 Regra geral (FAQ oficial)

- https://quaternius.com/faq — *"Each kit's license is listed in the details
  panel on the right of its page, and it's also included as a .txt file in the
  download"*; *"each kit uses either CC0 or the QAL License. The only difference
  is that QAL does not allow direct reselling."*

### 3.2 QAL v1.0 (texto integral lido)

- https://quaternius.com/license — *Quaternius Asset License (QAL) v1.0, "Last
  updated: 8/28/2026"*. §2 permite usar/copiar/modificar, **incorporar** a um
  Produto e distribuir **o Produto** (comercial inclusive, sem crédito). §3(a)
  veda: *"extract, repackage, sublicense, sell, or otherwise redistribute the
  Assets (in original or modified form) as a standalone asset, asset pack… whether
  for free or for payment, and whether alone or bundled with other assets. This
  restriction applies regardless of how much the Assets have been modified."*
  §5: rescisão por violação material de §3.
- **Veredicto QAL: BLOQUEADO para este pacote.** O Insurgência distribui um repo
  público FOSS com os GLBs em `assets/` (extraíveis, redistribuíveis por forks)
  — exatamente a redistribuição vedada por §3(a), ainda que o jogo compilado
  pudesse incorporá-los. Confirma §0.4 sem mudança material.
- Exemplos vivos de kits **QAL**: painel "License: QAL" em
  https://quaternius.com/packs/charactersfantasyraces.html (nov/2026) e
  https://quaternius.com/packs/bestiarydungeonmonsterskit.html (ago/2026) —
  ambos dizem "free to use in personal, educational and commercial projects",
  o que **não** os torna redistribuíveis como assets.

### 3.3 Kits CC0 (painel do kit)

- Exemplos vivos com "License: CC0" no painel: Medieval Village MegaKit
  (jan/2025) https://quaternius.com/packs/medievalvillagemegakit.html;
  Universal Animation Library (mar/2025) e Universal Animation Library 2
  (jan/2026), idas via busca, e Universal Base Characters (ago/2025).
- **Veredicto kits CC0: ACEITÁVEL** somente com (a) painel CC0 conferido na
  página do kit **e** (b) `.txt` de licença do download arquivado como snapshot
  (o `.txt` interno é **[NV]** nesta verificação — FAQ diz que ele acompanha o
  download). Nunca presumir "Quaternius = CC0": há kits recentes QAL.
- Nota técnica (não jurídica): Universal Base Characters declara *"Average 13k
  triangle count"* — excede tetos do projeto (§2.1 da síntese); problema de
  orçamento de malha, não de licença.

## 4. Poly Pizza — licença por modelo, sem scraping/IA **[EV]**

- ToS do detentor: https://poly.pizza/docs/tos — *"By downloading User Content
  made available by other Users, you agree to adhere to the terms of the Creative
  Commons license that applies at the time of download."* Limitações de uso
  automatizado: não raspar (`scrape the Services…`), proibição expressa de uso
  para scraping/mineração/treino de IA sem permissão escrita (TL;DR: *"No, you
  can't scrape the site to feed your shitty AI"*).
- Prova de que a licença varia **por modelo** (página de modelo do detentor):
  https://poly.pizza/m/ovFy5UldDq ("Cat") exibe *"Creative Commons Attribution"*
  com link `https://creativecommons.org/licenses/by/3.0/`. Bundles mistos
  exibem modelos CC-BY e CC0 lado a lado (ex.: Urban Clutter
  https://poly.pizza/bundle/Urban-Clutter-WS2QYG2Y121 — URL vista em busca;
  conferir no ato) — logo, **bundle não prova licença**.
- **Veredicto: CONDICIONAL.** Aceitáveis apenas modelos cuja licença visível no
  download seja CC0 ou CC BY (3.0/4.0), com crédito/autor/URL/snapshot datado
  por modelo no manifesto. Modelos BY-SA/`-NC`/`-ND` = rejeitar (§0.4).
  Aquisição manual, sem bots/scraping (ToS). Nenhum modelo específico foi
  aprovado nesta verificação — qualquer escolha futura é **[NV]** até snapshot.

## 5. Poly Haven — CC0 **[EV]**

- https://polyhaven.com/license — *"Our assets are all licensed as CC0"*;
  *"You can redistribute them, share them around, include them when sharing your
  own work, or even in a product you sell"*; sem crédito obrigatório.
- O ToS do **site** (mesma página) veda scraping sem permissão e protege
  conteúdo que **não** é asset (logos, renders de exemplo, textos) — o CC0 cobre
  os assets (HDRIs/texturas/modelos), não o site.
- **Veredicto: ACEITÁVEL** (inclusive HDRI derivado p/ skybox, com proveniência
  registrada). Sem mudança vs 12/12.

## 6. ambientCG — CC0 1.0 inclusive previews e arquivos brutos **[EV]**

- Docs do detentor: https://docs.ambientcg.com/license/ — *"All ambientCG assets
  are provided under the Creative Commons CC0 1.0 Universal License. This applies
  to the downloadable asset files and the material preview renders"*;
  *"You can copy, modify, distribute and perform the assets, even for commercial
  purposes, all without asking permission"*; *"You can include the raw files in
  your project, for example a video game."*
- **Veredicto: ACEITÁVEL**, inclusive embutir/redistribuir arquivos brutos no
  pacote — confirma e sustenta a nota de 12/12 ("inclui previews e brutos em
  jogo"). Crédito apreciado, não exigido.

## 7. kkyqr (itch.io) — CC0 na página do City Kit; licença é por página **[EV]**

- Página do detentor: https://kkyqr.itch.io/low-poly-city-kit — *"License: CC0
  1.0 (public domain), commercial use allowed, no credit required"*; seção
  Licença: *"Use it however you like… modify and redistribute it. Commercial use
  is allowed, no permission or payment needed. Attribution is optional"*.
  Devlog de 09/12/2026 na mesma página: pacote cresceu para **207 modelos**
  (era 129), mesma regra CC0 1.0 — mudança de contagem, **licença inalterada**.
- Divulgação de IA na mesma página (rodapé "AI Disclosure"): *"AI Assisted —
  Code, Graphics, Text"*, e no texto: *"Made with Blender, with Claude
  (Anthropic) as an assistant. No third-party models are included."*
- **Veredicto: ACEITÁVEL no eixo licença** para o City Kit tal como declarado em
  13/12/2026 (snapshot do `LICENSE` do zip = **[NV]**; nenhum download feito).
  **Eixo editorial IA = decisão do projeto [NV]** — assim como Townsfolk (§13),
  CC0 declarado não resolve sozinho a política editorial sobre assets com IA;
  registrar GO/NÃO-GO por escrito antes de embarcar. Outros pacotes kkyqr
  (ex.: Brazil Buildings Kit, também declarado CC0 1.0 na sua página) exigem
  conferência **página a página** — não extrapolar do autor. **[NV]** para os
  demais kits nesta verificação.

## 8. Game-Icons.net — CC BY 3.0 por ícone, com exceções CC0 **[EV]**

- https://game-icons.net/about.html — *"They are provided under the terms of the
  Creative Commons 3.0 BY license… as long as you credit the original author"*;
  modelo sugerido: *"Icons made by {author}. Available on
  https://game-icons.net"*.
- Página por ícone (regra): https://game-icons.net/1x1/lorc/bowman.html —
  *"by Lorc under CC BY 3.0"* (link para `creativecommons.org/licenses/by/3.0/`).
- Exceção verificada ao vivo: https://game-icons.net/1x1/various-artists/salmon.html
  — *"by Various artists under CC0 PDD"*. FAQ https://game-icons.net/faq.html —
  *"provided under the CC-BY license (or even Public Domain for some of them),
  which means that you can use them freely… as long as you credit back the
  authors"*; em jogo, crédito acessível por menu é o exemplo dado.
- **Veredicto: CONDICIONAL/ACEITÁVEL como interino.** Cada ícone entra só com
  autor + licença da **página daquele ícone** preservados no manifesto e nos
  créditos do jogo (CC-BY-3.0 exige incluir cópia/URI da licença e manter
  avisos — ver §14). Ícone sem página conferida = **[NV]**, não embarcar.
  Destino final continua o conjunto original (§7.2 da síntese).

## 9. Lucide — ISC, com subconjunto MIT derivado do Feather **[EV]**

- Texto integral do detentor (GitHub do projeto):
  https://raw.githubusercontent.com/lucide-icons/lucide/main/LICENSE —
  *"ISC License… Permission to use, copy, modify, and/or distribute this software
  for any purpose with or without fee is hereby granted, provided that the above
  copyright notice and this permission notice appear in all copies."*
- Mesmo arquivo traz bloco separado: lista de ícones *"derived from the Feather
  project"* sob **MIT License**, *"Copyright (c) 2013-present Cole Bemis"*.
- **Veredicto: ACEITÁVEL** para chrome de UI. Obrigatório preservar **os dois**
  avisos conforme o ícone: ISC/© Lucide Icons and Contributors no geral; MIT/
  © Cole Bemis nos ícones Feather-derivados. Atenção local: o `MIT.txt` atual em
  `assets/LICENSES/` é da **autora do projeto** — não confundir com o MIT do
  subconjunto Lucide/Feather ao anotar inventário futuro.

## 10. Mixamo (Adobe) — BLOQUEADO como fonte de arquivo bruto **[EV página da comunidade Adobe; NV helpx]**

- FAQ de licenciamento na comunidade Adobe (página oficial do detentor, lida ao
  vivo): https://community.adobe.com/t5/mixamo-discussions/mixamo-faq-licensing-royalties-ownership-eula-and-tos/td-p/13234775
  — gratuito, uso comercial/não comercial ilimitado *"during that preview"*;
  **YES**: Video Games, DLC. **NO**: *"Blueprints, templates, or asset packages
  for video game engines which redistribute character or animation raw files as
  the product"*; *"Any type of free distribution of character or animation raw
  files"*; *"You may not distribute the files to customers or non-team members"*;
  única exceção de pesquisa vedada: treinar modelos de ML. Sem crédito exigido.
- Tentativas ao vivo em 13/12/2026 **sem leitura direta**: página
  https://helpx.adobe.com/creative-cloud/faq/mixamo-faq.html retornou **403** e o
  PDF dos Mixamo Additional Terms (2021-06-23, citado em busca) não pôde ser
  lido pelo fetcher — ambos **[NV]** nesta data; o veredicto apoia-se na página
  da comunidade acima, não neles.
- **Veredicto: BLOQUEADO para o pacote público.** Mesmo que animações embutidas
  num produto compilado sejam o uso permitido descrito, publicar GLB/FBX crus
  (ou qualquer asset extraível como produto) num repo FOSS redistribuível viola
  a vedação de distribuição de arquivos brutos a não-membros — idêntico ao
  bloqueio QAL. Confirma §0.4/§2.1; sem mudança.

## 11. Unity Asset Store — BLOQUEADO como fonte de arquivo bruto **[EV]**

- Termos/EULA do detentor: https://unity.com/legal/as-terms (atualizado
  04/12/2024, lido ao vivo). §3.5 veda usar/reproduzir/distribuir/
  sublicenciar/comercializar asset fora do EULA. Apêndice 1 (EULA) §2.2.1:
  licença *"non-exclusive, **non-transferable**…"* apenas para **incorporar**
  o asset **com conteúdo original substancial** a um "Licensed Product" *"as an
  embedded component"*, distribuir o asset **como incorporado**, modificar
  (exceto SDK sem autorização) e monetizar **dentro** do produto; §2.2.1.1(d)
  veda qualquer outro uso/distribuição/sublicença/revenda. Assets "Restricted"
  têm termos próprios (§2.2.2) e, via FAQ/Support da Unity consultados em busca,
  não são para uso comercial. §3.8(v)/2.2.1.1(g): vedado treinar IA/ML com
  assets sem consentimento expresso.
- **Veredicto: BLOQUEADO para o pacote público.** Licença pessoal/não
  transferível, por assento em *Extension Assets*, só para embutir em produto —
  incompatível com redistribuir arquivos-fonte em repo FOSS/forks. Qualquer
  asset com EULA não padrão/"Restricted" exigiria licença individual expressa
  **[NV]** — não presumir. Confirma §0.4; sem mudança.

## 12. SPDX License List e REUSE 3.3 **[EV]**

### 12.1 Lista SPDX

- https://spdx.org/licenses/ — *"Version: 3.29.0 2026-09-16"*; lista oficial de
  identificadores curtos com nome completo, texto e URL canônica.
- Páginas confirmadas ao vivo: `CC0-1.0`
  (https://spdx.org/licenses/CC0-1.0.html), `CC-BY-3.0`
  (https://spdx.org/licenses/CC-BY-3.0.html), `ISC`
  (https://spdx.org/licenses/ISC.html); na listagem constam ainda `CC-BY-4.0`,
  `MIT` e `OFL-1.1` — todos os identificadores usados hoje/projetados existem.
- **QAL não tem identificador SPDX**: busca `site:spdx.org/licenses Quaternius
  QAL` sem resultados em 13/12/2026 (ausência **[NV]** exaustiva, mas coerente
  com licença proprietária do detentor). Se QAL fosse algum dia anotado, a
  regra REUSE abaixo exigiria `LicenseRef-…` — moot, pois QAL está bloqueado.

### 12.2 Spec REUSE 3.3

- https://reuse.software/spec-3.3/ — *REUSE Specification Version 3.3,
  2024-11-14*. Regras centrais lidas: todo *Covered File* precisa de informação
  de licenciamento (comentário no arquivo é o método recomendado; `REUSE.toml`;
  DEP5 **depreciado** — `REUSE.toml` e DEP5 são mutuamente exclusivos);
  `REUSE.toml` exige `version = 1`; *"A Project MUST include a License File for
  every license under which Covered Files are licensed"* em `LICENSES/` com nome
  = identificador SPDX; *"A Project MUST NOT include License Files for licenses
  under which none of the files in the Project are licensed"* e *"The LICENSES/
  directory MUST NOT include any other files"*; licença fora da Lista SPDX ⇒
  identificador obrigatório `LicenseRef-[idstring]`; `path` de anotação é
  relativo ao diretório do `REUSE.toml`, glob `*`/`**`, precedência padrão
  `closest`, e em múltiplas anotações do mesmo arquivo **vence a última** que
  cobre o arquivo.

### 12.3 Cruzamento com o estado local **[EV local]**

- `assets/REUSE.toml` declara `version = 1`, usa `precedence = "closest"` e
  anota fontes/`LICENSES`/autoria do projeto — alinhado à spec em forma.
- **Divergência textual a testar [NV]**: as anotações usam caminhos com prefixo
  de raiz do repo (`path = "assets/fonts/**"` etc.) estando o arquivo em
  `assets/REUSE.toml`; pela spec o caminho resolve relativo ao diretório do
  arquivo e caminho inexistente é ignorado. Sem executar a ferramenta REUSE
  nesta verificação, fica **[NV]** se as anotações casam de fato — rodar o lint
  antes de declarar conformidade.
- **Licenças sem uso atual**: `assets/LICENSES/` contém `CC0-1.0.txt` e
  `CC-BY-4.0.txt` sem nenhum asset coberto anotado sob esses identificadores
  (hoje só OFL-1.1 nas fontes e MIT na autoria) — pela regra citada, arquivo de
  licença sem arquivo licenciado é não conformidade até o primeiro asset CC0/
  CC-BY entrar (cada arquivo de licença anota a si mesmo em `REUSE.toml`).
  Faltam, para uso futuro já previsto: `CC-BY-3.0.txt` (Game-Icons/Poly Pizza),
  `ISC.txt` (Lucide) — só devem entrar **quando** o primeiro arquivo coberto
  entrar, um por identificador efetivamente usado.

## 13. Townsfolk (Left It Running) — CC0 declarado, pago e com IA: BLOQUEADO como embarque **[EV página; NV snapshot]**

- É **esta** página a referência "Townsfolk" da síntese (§2.4) e do briefing 123
  (não confundir com outros pacotes homônimos — ver nota abaixo):
  https://leftitrunning.itch.io/animated-townsfolk
- **Licença declarada:** *"Licence: CC0. Public domain. Use them in anything,
  commercial projects included. No credit needed."* (página, seção Licence).
- **Preço/tiers ao vivo em 13/12/2026:** Free starter (Postman, Baker, Kid);
  **Full $5.95+** — todos os 12 personagens, 7 clipes, props e paletas; **Full +
  source $9.95+** (acrescenta `.blend`, código Python e demo Godot). Promoção da
  página: *"Christmas sale, until Saturday 2 January: 40% off… Full $3.57 instead
  of $5.95, Full + source $5.97 instead of $9.95."* O Police Officer (com Radio)
  entrou na **1.1 (1 Dec)** dentro do Full/Full+source — **sem custo extra** —
  e o Police Officer/Nurse/Firefighter/Gardener são personagens do tier pago.
- **Declaração de IA (página):** seção *"Made by an AI"* — *"Every character in
  this pack was built by Claude (an AI made by Anthropic) writing Python code
  for Blender: the meshes, the rigs, the animations and the palette textures all
  come from that code"*; rodapé "AI Disclosure: AI Assisted — Code, Graphics,
  Text". A própria página avisa: quem não quer assets feitos por IA não deve
  usar o pacote.
- **Veredicto em dois eixos:** (i) **licença** — CC0 declarado cobrindo o pacote
  torna o *uso* juridicamente admissível no FOSS **se** confirmado pelo arquivo
  de licença do download (snapshot local = **[NV]**, ausente em
  `assets/LICENSES/`); pagar o tier é barreira de *acesso*, não cláusula de
  licença CC0. (ii) **editorial/proveniência** — segue **BLOQUEADO como fonte de
  embarque direto** até GO/NÃO-GO editorial escrito do projeto (pendente em
  12/12; nada mudou nesse eixo em 13/12), snapshot datado da página + licença
  do download + hash, revisão de insígnia/marcas do Policial e teste no Bevy
  0.20.1 **[NV]**. Uso como referência de proporção/prop permanece o default.
- **Desambiguação:** existe outro pacote chamado "Gothic Townsfolk"
  (godver3, pago, *"Don't resell or redistribute the models as assets"*,
  *"No generative AI was used"* — https://godver3.itch.io/gothic-townsfolk,
  lido em 13/12/2026). É pacote **distinto**, com licença distinta; não usar
  seus termos nem seu preço para o Townsfolk de Left It Running, e vice-versa.
- **Mudança vs 12/12:** nenhuma material — preços, tiers, venda até 2/jan e
  inclusão do Policial na 1.1 já constavam do briefing 123 de 12/12; a página
  foi atualizada ("2 days ago" em 13/12) sem alterar esses termos.

## 14. BLOQUEADO — relações consolidadas e o que falta para liberar

**Bloqueado no pacote público redistribuível (não baixar-para-embarcar):**

1. **Quaternius sob QAL** (§3.2) — redistribuição de assets vedada mesmo
   modificados; só kits com painel CC0 + snapshot do `.txt` (§3.3).
2. **Mixamo** (§10) e **Unity Asset Store** (§11) — arquivos brutos não
   distribuíveis / licença não transferível; embutir em produto compilado é
   outro objeto (e o repo FOSS não é esse objeto).
3. **Townsfolk como arte embarcada** (§13) — até GO editorial + snapshot +
   hash + revisão de marcas; licença CC0 declarada não libera sozinha.
4. **Qualquer Poly Pizza/Game-Icons sem licença do modelo/ícone específico**
   (§§4, 8), e qualquer item BY-SA/`-NC`/`-ND` onde aparecer (§0.4).
5. **Tiers pagos não snapshotados** — KayKit EXTRA/SOURCE (§2) e equivalentes
   kkyqr/Quaternius Pro/Source além do subset cuja licença foi lida: conteúdo
   pago ≠ licença lida = **[NV]**.

**Para liberar qualquer item futuro (ordem de §0.4/§11):** snapshot datado da
página do detentor + texto integral em `assets/LICENSES/<SPDX-ID>.txt` (só
identificadores em uso) + linha no manifesto (autor, URL exata, data de acesso,
SHA-256, edições) + anotação em `REUSE.toml` validada pela ferramenta **[NV]**
(§12.3). Nenhum item novo desta lista entra em `assets/` sem isso.

**Mudanças vs síntese de 12/12 (§0.4):** nenhuma alteração material de veredicto.
Novidades só de detalhe: QAL v1.0 com data de atualização 28/08/2026 e kits QAL
recentes (ago/nov 2026) coexistindo com kits CC0; kkyqr City Kit em 207 modelos
desde 09/12/2026 (licença CC0 inalterada); Townsfolk com mesma tabela de preços/
venda e Policial já incluso na 1.1; helpx do Mixamo inacessível por 403 e PDF de
termos não lido pelo fetcher em 13/12 (o FAQ da comunidade Adobe foi lido).
Divergência local nova apontada: caminhos `assets/…` dentro de
`assets/REUSE.toml` e arquivos `CC0-1.0.txt`/`CC-BY-4.0.txt` ainda sem uso (§12.3).
