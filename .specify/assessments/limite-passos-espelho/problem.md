# Problem: limite de passos do espelho (112)

O cliente de teste da rede encerra silenciosamente partidas longas (`completo: false`) por um teto fixo de 20.000 updates, não por divergência. Qualquer critério do §16.4 que exija mais de ~20 s de partida (nível, canalização, vitória, recarga completa) fica inalcançável na rede, e o sintoma parece "lag", mascarando a causa.
