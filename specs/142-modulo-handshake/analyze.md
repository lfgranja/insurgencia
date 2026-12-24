# Analyze (142) - read-only

- **A1 [BAIXO]**: `estado.recusados.insert(entidade)` impede nova `Ola` do mesmo link; o cliente encerra ao receber a recusa.
- **A2 [BAIXO]**: a checagem ocorre antes do Desafio de token; com token ativo o fluxo é hash ok → desafio → prova → atribuir peer.
- **A3 [BAIXO]**: `exigir_hash_modulo` deve ser chamado antes de aceitar links; documentado no método; testes o chamam antes do client.
- **A4 [BAIXO]**: o cliente Bevy (`EspectadorCompartilhado`) não envia hash (sem flag de Módulo); quando o servidor exigir módulo, o cliente gráfico precisará de parâmetro em ciclo próprio — declarado fora do escopo.
- Nenhum CRITICAL/HIGH.
