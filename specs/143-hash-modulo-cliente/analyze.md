# Analyze (143) - read-only

- **A1 [BAIXO]**: `argumento_hash_modulo_de` ignora o valor ausente/iniciado por `--` retornando `None` após aviso; o cliente segue sem hash (servidor que exige recusará com `modulo divergente`), mesmo padrão de `argumento_servidor_de`.
- **A2 [BAIXO]**: `EspectadorCompartilhado::novo` (sem fila) não tem variante com hash; só o cliente jogável usa `novo_com_fila_hash`, suficiente para a fatia.
- **A3 [BAIXO]**: thread do espectador em teste com hash divergente terminaria no `Recusa`, mas o servidor esperaria conexões; coberto no nível `ClienteRede` (spec 142) e o teste de espectador só cobre o aceite.
- Nenhum CRITICAL/HIGH.
