# Concept — opções

## Opção A (recomendada) — hash opcional na `Ola` + exigência opcional no servidor

- `MensagemCliente::Ola { versao, hash_modulo: Option<String> }` com `#[serde(default)]` (clientes antigos desserializam `None`; `VERSAO_REDE` permanece 2).
- `EstadoServidor.hash_modulo: Option<String>`; `ServidorRede::exigir_hash_modulo(Option<String>)` (None = rede aberta, comportamento atual).
- Na `Ola`, servidor compara `hash_modulo` apresentado com o esperado; divergência/ausência ⇒ `Recusa { codigo: "modulo divergente" }` (constante `RECUSA_MODULO_DIVERGENTE`), link em `recusados`, sem `BemVindo`.
- `EstadoCliente.hash_modulo: Option<String>`; `ClienteRede::definir_hash_modulo(Option<String>)` antes do primeiro passo; `Ola` envia o hash.
- Cliente que recebe `modulo divergente` registra a recusa e termina (`terminou = true`).

## Opção B — subir `VERSAO_REDE` para 3

Quebraria clientes/testes existentes sem ganho: o campo `Option` já distingue presença/ausência. Descartada.

## Opção C — trocar hash fora do handshake (mensagem própria)

Adicionaria um round-trip antes da identidade e uma janela em que o link existe sem módulo; a `Ola` é o lugar natural do contrato de abertura. Descartada.
