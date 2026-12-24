# Problem — cliente gráfico não consegue apresentar hash de Módulo

Com um servidor de rede que exige `hash_modulo` (`ServidorRede::exigir_hash_modulo`, spec 142), o cliente Bevy (`--servidor`) envia `Ola` sem hash e é recusado (`modulo divergente`), pois `EspectadorCompartilhado` não tem parâmetro para repassar o hash. O consumidor é o jogador do cliente gráfico conectado e os exemplos de rede.
