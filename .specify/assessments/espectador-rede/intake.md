# Intake: espectador na rede (116)

**Desvios:** nenhum.

## Vozes

- **Fonte (assess `fatia-jogavel-rede`, fase 2)**: o cliente jogável conecta (`--servidor`), espelha snapshots e renderiza.
- **Operador**: continuar a fatia jogável.
- **Captura (código atual)**: `ClienteRede` é o cliente de teste: envia mover/forja/roteiro por padrão e não expõe o `Mundo` espelhado; não há modo somente-recepção para um cliente conectado.

## Restate neutro

Falta um cliente de rede que apenas conecte e espelhe (sem enviar comandos) e exponha o estado espelhado - a peça que o cliente jogável precisa para renderizar o servidor.

## NEEDS CLARIFICATION

Nenhuma.
