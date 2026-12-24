# Problem — handshake UDP não vincula o cliente ao mesmo Módulo

Dois clientes podem entrar na mesma partida com Módulos diferentes (ou sem Módulo) porque a `Ola` só informa a versão do protocolo; o servidor não tem como recusar um `content_hash` divergente como faz o caminho CLI `--modulo`. Consumidor: `ServidorRede`/`ClienteRede` e o aceite de rede (specs 100–121).
