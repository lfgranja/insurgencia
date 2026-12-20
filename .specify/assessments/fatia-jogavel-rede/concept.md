# Concept: fatia jogável na rede

## Opções

- **A**: `cliente` passa a depender de `insurgencia-servidor` (lib) e reusa `ClienteRede` + protocolo. Menor esforço; acopla cliente→servidor e puxa `lightyear` para o cliente.
- **B (recomendada)**: extrair a camada de rede compartilhada (`protocolo` + núcleo cliente/servidor) para um crate próprio consumido por `servidor` e `cliente`. Seam limpo, sem duplicar protocolo; custo de refatoração maior.
- **C**: o cliente fala o protocolo direto (duplicando tipos). Rejeitada: divergência garantida entre as pontas.
- **D (do-nothing)**: manter solo jogável e a bancada de rede separada. Rejeitada: o operador pediu explicitamente uma fatia jogável em rede e o consumidor (jogador) existe.

## Recomendação

B em fases, porque a fatia jogável precisa das duas pontas falando o mesmo protocolo e o cliente não deve virar dependente do servidor de teste.

## Decomposição proposta (pesos iguais; cada fase = 1 ciclo)

1. Extrair `crates/rede` com `protocolo` + conexão cliente/servidor; migrar `servidor`.
2. Cliente jogável conecta (`--servidor <addr>`), espelha snapshots e renderiza o mundo semeado.
3. Entrada do jogador (teclas) vira `Comando` na rede; servidor valida (já valida).
4. Fatia jogável em 2 máquinas na LAN, com roteiro de teste manual documentado.
