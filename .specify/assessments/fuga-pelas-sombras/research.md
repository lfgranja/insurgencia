# Research — Fuga pelas Sombras

Fontes primárias locais (sem pesquisa externa; nenhuma muda o desenho):

- GDD §10.4 (Agitador W): custo 25 Fôlego; execução 0,3 s; alcance pessoal; recarga 12 s; efeito 3 s de invisibilidade, 5 s a até 3 m de estrutura/muro; atacar ou usar habilidade quebra; torre a 4 m ou Análise Materialista revela. `[HIPÓTESE]` nos valores.
- GDD §10.1: W desbloqueia no nível 2; Fôlego máximo 100; silêncio impede habilidades (não ataques básicos).
- Código (`origin/dev`): não há sistema de visão nem torres no núcleo — `invisivel` como campo de ticks + recarga no padrão de `escudo`/`armadilha` (`avancar_escudos`/`avancar_armadilhas`) é o menor corte; `nivel_minimo_para_acao` já mapeia W=2; barreiras são as estruturas/muros existentes para o bônus de duração. Revelação por torre/análise fica fora do corte (sem as entidades), registrado no `analyze.md` do ciclo.
- Cliente: tecla `I` livre (grep KeyI = 0); padrão de ação validada no espelho (`solicitar_critico`, ciclo 067) reutilizável sem destino.
