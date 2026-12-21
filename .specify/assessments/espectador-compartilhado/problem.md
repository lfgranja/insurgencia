# Problem: espectador compartilhado (118)

O único modo de espelhar a rede hoje é bloquear a thread chamadora no `ClienteRede`. O cliente jogável é um app Bevy com loop de render; ele precisa de um espelho atualizado em paralelo, sem compartilhar o `App` (que não é `Send`).
