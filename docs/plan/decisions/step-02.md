# Decisões do passo 2

A medição está no [relatório](../../reports/documentation-02/stop-1.md).

## D-19
**O passo 2 corrige os dois erros da câmera, o R1 e o zoom que abre quando ela inclina, em dois commits de código (a pessoa, 2026-12-30; proposta e recomendação do agente; as condições, da pessoa).**
- **Medido:** pedindo 60 graus com a câmera a 45, só o R1 corrigido entrega 78; com os dois, 60. [Relatório](../../reports/documentation-02/stop-1.md), seções 3 e 5.
- **Condições (da pessoa):**
  - primeiro commit: só o R1, e o teste da matriz com os valores exatos do livro; segundo commit: o zoom;
  - um teste mede o ângulo de visão que a câmera entrega, reta e inclinada, calculado sem usar `view_transform`; ele precisa falhar com a fórmula do livro;
  - a spec separa a previsão das 9 cenas em duas: o que muda só com o R1 e o que muda com o zoom;
  - as referências são trocadas uma vez só, no fim, depois do "pode gravar" da pessoa.
- **Confirmado pela pessoa (2026-12-30):** o ângulo esperado não usa `view_transform`; a câmera testada usa.
- **Condição (da pessoa):** a tabela do ângulo entra na spec.

| 60 graus pedidos, 201 pixels; esperado 59,75 | Hoje | Só R1 | R1 e zoom |
|---|---|---|---|
| Câmera reta | 59,75, passa | 59,75, passa | 59,75, passa |
| Câmera inclinada 45 graus | 44,22, falha | 78,18, falha | 59,75, passa |

- **Protótipo, em cópias:** câmera reta passa sempre; inclinada, falha com o código de hoje e com a fórmula do livro, e passa com o zoom corrigido.
- **Do R1 para o zoom, medido em cópias:** `cap4`, `cap5` e `cap6`, 0; `cap7`, 17,97%; `cap9`, 15,64%; `cap10`, 20,72%; `cap11`, 14,64%; `cap12`, 11,21%; `cap13`, 17,85%; `cap14`, 50,66%; `cap15`, 9,46%; `cena_video`, 63,94%.
- **Recusadas:** só o R1, porque o zoom continua errado; o R1 agora e o zoom no passo 6, porque as mesmas 9 imagens e o hash do Librarian mudariam duas vezes.
- **Onde entra:** spec do passo 2: "O que muda", testes, previsão, P1, P2 e fechamento; `plan.md`, linha do passo 2.

## D-20
**A câmera se afasta do livro num ponto: os eixos lateral e vertical passam a ter comprimento 1 (a pessoa, 2026-12-30; proposta do agente).**
- **Por quê (razão do agente, na proposta aceita):** na fórmula do livro esses eixos encolhem quando a câmera inclina, e a imagem abre mais do que o ângulo pedido. Com comprimento 1, a câmera entrega o ângulo pedido e usa a mesma conta do three.js, prevista para a página do passo 6.
- **Condição (da pessoa):** no segundo commit, o comentário do teste mantém visíveis os valores do livro e a conta que leva aos novos.
- **Onde entra:** spec do passo 2, P2; comentários em `src/transformations.rs`, no código e no teste (D-11).

## D-21
**Os dois testes de hash da câmera ficam, e o valor é trocado nos dois commits, com a origem escrita ao lado (a pessoa, 2026-12-30; proposta e recomendação do agente; as condições, da pessoa).**
- **Valores calculados com a matriz por ângulos,** numa cópia sem a correção; os quatro bateram com o código corrigido:

| Teste em `src/camera.rs` | Commit 1, só R1 | Commit 2, R1 e zoom |
|---|---|---|
| `render_preserves_complete_reflective_scene` | `3a245800d8a37ef12f7a701cf740d3ec5f480e21cf8fe9a8fc4a0ec9c876da87` | `23c7124696353485114cf8f0608f9b774e95310f79fab52c58d21f6daeb9119e` |
| `external_scene_render_is_visually_stable` | `f95d2f3a78cf226612a4a0a7dec034d4dfb9af1200f85bc54a5ae72c488d12ff` | `04a01563ed880b5ebd832df7cfee28a4b1a6de12ce992f9b71cfb7b542b13fc2` |

- **Condições (da pessoa):**
  - o comentário de cada teste diz o que ele prova e o que não prova: avisa que a imagem mudou, não que ela está certa;
  - a spec ensina a refazer a conta por ângulos, para outra pessoa chegar aos quatro valores sem usar `view_transform`;
  - se algum hash sair diferente do calculado, parada; o esperado não é trocado pelo obtido.
- **A conta, para a spec** (vale com `up` = (0, 1, 0)): com d = `to` - `from`, giro g = atan2(d.x, d.z) e inclinação p = atan2(d.y, raiz(d.x² + d.z²)):
  - lateral = (-cos g, 0, sen g); vertical = (-sen g · sen p, cos p, -cos g · sen p); olhar = (sen g · cos p, sen p, cos g · cos p);
  - linhas da matriz: lateral, vertical, -olhar e (0, 0, 0, 1); a quarta coluna de cada uma das três primeiras é menos o produto escalar da linha com `from`;
  - só R1: multiplicar lateral e vertical por cos p. R1 e zoom: deixar como estão;
  - numa cópia descartável, pôr essa matriz no lugar da resposta de `view_transform`, rodar os dois testes e ler o hash obtido;
  - câmeras: (0, 1, -5) para (0, 0, 0) no primeiro teste; (0, 2.5, -10) para (0, 0.5, 1) no segundo.
- **Recusadas:** apagar os testes, porque o `cargo test` deixaria de avisar; trocar uma vez só, porque o primeiro commit ficaria com dois testes vermelhos.
- **Onde entra:** spec do passo 2: testes, P1, P2, parada obrigatória e "Como refazer a conta"; `src/camera.rs`, comentário dos dois testes.

## D-22
**As imagens da raiz são regravadas uma vez só, depois do passo 5 e obrigatoriamente antes do pull request da `enki` para a `master` (a pessoa, 2026-12-30; proposta e recomendação do agente; as condições, da pessoa).**
- **Condições (da pessoa):**
  - o pull request não abre com o README mostrando a câmera antiga;
  - as 6 imagens do README sem programa que as refaça são decididas pela pessoa nessa hora;
  - o README não muda no passo 2;
  - a spec diz: as imagens da raiz mostram a câmera antiga; as de conferência estão em `tools/ruler/refs/` e mostram o que o código desenha.
- **Recusadas:** deixar sem data; regravar no passo 2, porque os passos 4 e 5 devem mudar as mesmas imagens de novo.
- **Onde entra:** `status.md`, "Para acompanhar" (já está lá); spec do passo 2, "O que não muda" e "Limites que ficam".

## D-23
**O Librarian não é atualizado no passo 2; o gatilho é o dia em que a pessoa o levar para um commit novo, e essa parte é dela (a pessoa, 2026-12-30; opções do agente, que recomendou outra; a trava, da pessoa).**
- **Por quê (da pessoa):** o Librarian mede outro clone, parado no commit `e38254b`, que ninguém toca. A correção não chega nele agora.
- **Condições (da pessoa):**
  - o relatório de fechamento leva os hashes e as contagens de antes e depois das duas imagens;
  - **trava do passo 3:** ele não começa sem uma medida nova de tempo e de contagem, feita no commit que fechar o passo 2; nenhum número de antes da câmera entra na comparação de performance;
  - a queda de 12% na contagem é registrada como efeito da câmera, não como ganho.
- **Recusadas:** a pessoa atualizar o Librarian depois do CI verde e antes do passo 3 (a recomendada pelo agente); atualizar antes do push.
- **Onde entra:** spec do passo 2, "Efeito no Librarian" e fechamento; `plan.md`, linha do passo 3; `status.md`.

## D-24
**A P2 ganha um teste: numa câmera girada e inclinada, o raio do centro da imagem passa pelo alvo (a pessoa, 2026-12-30; proposta e recomendação do agente, a partir da revisão da P1).**
- **Por quê (razão do agente, na proposta aceita):** as 9 cenas da régua que usam a câmera ficam em x = 0 e olham para x = 0. Se a parte x do olhar for estragada, só o teste da matriz do livro avisa, e a P2 muda esse teste.
- **O que ele não pega:** o zoom errado, que não desvia o raio do centro. Para o zoom existe o teste do ângulo (D-19).
- **Consequência:** a P2 passa de 220 para 221 testes.
- **Recusada:** deixar um teste só vigiando essa parte.
- **Onde entra:** spec do passo 2, caso 8, contagem de testes, P2 e critério de pronto.

## D-25
**O teste da D-24 confere, além do raio do centro, a distância em que a câmera põe o alvo; completa a D-24 (a pessoa, 2026-12-31; achado, proposta e recomendação do agente).**
- **Por quê (medido numa cópia, antes de mudar o código):** a D-24 supunha que o raio do centro sairia do alvo com a parte x do olhar estragada. Não sai: a direção dele vem só dos eixos lateral e vertical. Com x zerado ou dobrado, ele continua passando pelo alvo; com o sinal trocado, só erra se a câmera estiver muito virada para o lado.
- **O que o teste ganha:** o alvo, visto pela câmera, fica em (0, 0, -distância). O valor é feito à mão, sem `view_transform`.
- **Consequência:** continuam 221 testes. O caso 8 da spec muda.
- **Recusadas:** só o raio, com uma câmera muito virada, que não acusa x zerado nem dobrado; parar a P2.
- **Onde entra:** spec do passo 2, caso 8; `src/camera.rs`, no teste.

## D-26
**A câmera que olha na direção do `up` fica como está no passo 2 e é resolvida no passo 6 (a pessoa, 2026-12-31; opções e recomendação do agente, a partir da revisão da P2; as condições, da pessoa).**
- **O risco nasceu no passo 2, na P2.** Antes o programa quebrava; agora pode sair imagem torta, sem aviso. O `.normalize()` do eixo lateral estica até 1 o resto de arredondamento que deveria ser zero.
- **Condições (da pessoa):**
  - o passo 6 não fecha sem resolver esse caso. Quem decide como é a pessoa: mensagem de erro ou a vista de cima funcionando;
  - até lá, nenhuma cena nova da régua, nem do passo 5, pode olhar na direção do `up`.
- **Recusada:** pôr a trava já na P2, com mudança na spec, mais um teste, revisão e portão de novo.
- **Onde entra:** `status.md`, "Para acompanhar"; `plan.md`, passos 5 e 6 e "Em aberto"; spec do passo 2, "Limites que ficam".
