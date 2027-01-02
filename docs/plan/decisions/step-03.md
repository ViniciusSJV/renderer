# Decisões do passo 3

A medição está no [relatório](../../reports/documentation-03/stop-1.md). As mudanças são citadas pelo número da seção 5 dele.

## D-27
**Entram as sete mudanças, sem a F (dividir linha a linha) e sem a A (parar no acerto mais perto) (a pessoa, 2026-12-31; proposta e recomendação do agente; as condições, da pessoa).**
- **Condições:** os 10 erros plantados precisam ser pegos por teste ou pela régua antes de qualquer mudança; uma mudança por commit, com os 12 hashes idênticos; se uma não der o ganho previsto, parar e mostrar antes do commit.
- **Recusadas:** as sete e a A, que rende pouco e é a de maior risco para a imagem; só as quatro pequenas.
- **Onde entra:** spec do passo 3: P1 a P8, "Previsão do ganho".

## D-28
**A compilação com LTO entra por último (a pessoa, 2026-12-31; proposta e recomendação do agente; a condição, da pessoa).**
- **Condição:** o fechamento mostra o tempo com e sem ela, para separar o ganho do código do ganho do compilador.
- **Recusada:** deixar de fora.
- **Onde entra:** spec do passo 3: P8 e P9.

## D-29
**A regra para chamar de ganho é a da seção 7 do relatório (a pessoa, 2026-12-31; proposta e recomendação do agente).**
- **A regra:** pelo menos 5 rodadas em rodízio, com o antigo repetido como controle; numa das cenas, mediana de 3% ou mais, e mais rápido em todas as rodadas; na `librarian_measure`, 10% ou mais enquanto o controle variar mais que 3%; nenhuma cena piora mais de 3%.
- **Recusada:** 5% em toda cena.
- **Onde entra:** spec do passo 3: "Como medir o tempo".

## D-30
**Autorizado mover um `count!()` e pôr outros nas funções novas (a pessoa, 2026-12-31; proposta e recomendação do agente; as condições, da pessoa).**
- **Ampliada em 2026-12-31 (a pessoa, ao validar a spec):** são dois contadores movidos, o da caixa e o do triângulo.
- **Condições:** o antes e o depois contam a mesma coisa, do mesmo jeito; queda que venha de contador movido ou retirado não é ganho e fica escrita à parte.
- **Recusada:** não tocar.
- **Onde entra:** spec do passo 3: "Contadores".

## D-31
**Os dois defeitos ligados ao passo 3 (transform mudado depois de `World::new` e `t` NaN) continuam em "Para acompanhar" (a pessoa, 2026-12-31; proposta e recomendação do agente; a exceção, da pessoa).**
- **Exceção (da pessoa):** a sombra não pode passar a ignorar `t` NaN em silêncio; o comportamento continua o de hoje, com teste; se custar mais de 3%, parar e mostrar. **Relaxada pela D-34.**
- **Medido depois:** manter o NaN exatamente como hoje custou 0,4% na `cena_video` e 5,1% na `librarian_measure`.
- **Recusada:** corrigir os dois em paradas próprias.
- **Onde entra:** spec do passo 3: "Limites que ficam"; `status.md`.

## D-32
**O `t` NaN seria conferido uma vez, na montagem do mundo (a pessoa, 2026-12-31; recomendação do agente). Substituída pela D-34.**
- **Condição (da pessoa):** antes de medir, tentar quebrar a premissa de que objeto válido não gera `t` NaN.
- **O que se achou:** a premissa é falsa. Um cubo ampliado cerca de 58 mil vezes ou mais gera, com o raio saindo exatamente de um canto; uma esfera na escala 1e200 também.
- **Onde entra:** `status.md`, "Para acompanhar".

## D-33
**As inversas que sobram ficam de fora (a pessoa, 2026-12-31; medição do agente, a pedido da pessoa).**
- **Por quê (da pessoa):** ganham 1,5% na `cena_video`, o mesmo motivo da recusa da A, e guardam um dado que pode envelhecer.
- **De onde vêm, em 4K** (`librarian_measure` e `cena_video`): a normal em objeto com transform, 14,2 mi e 8,8 mi; o padrão da parede, repetido por luz, 10,0 mi e 15,2 mi.
- **Para reabrir, se a pessoa quiser** (cópia, imagens idênticas até os bits, contra as sete):

| | `librarian_measure` 4K | `cena_video` 4K | Linhas a mais |
|---|---:|---:|---:|
| Uma inversa por acerto | -7,7% | -1,3% | 35 |
| Reaproveitar as que o mundo guarda | -11,0% | -1,5% | 43 |

- **Onde entra:** spec do passo 3: "Limites que ficam"; `status.md`.

## D-34
**A sombra só reage ao `t` NaN que aparecer (a pessoa, 2026-12-31). Substitui a D-32 e relaxa a exceção da D-31.**
- **Por quê (da pessoa):** a condição era rígida demais. Se outro objeto já tapa a luz, o ponto está na sombra, com ou sem um `t` NaN atrás dele.
- **Condições (da pessoa):**
  - a sombra para no primeiro acerto válido; `t` NaN que apareça antes disso quebra o programa e nunca vira "sem sombra" em silêncio;
  - a correção do plano continua; a conferência na montagem sai, inclusive a das malhas, se não for mais necessária; se for, dizer por quê;
  - testes: NaN sozinho no caminho da luz quebra; NaN atrás de um objeto que tapa a luz dá sombra;
  - procurar um caso em que a regra dê sombra errada; se achar, parar e mostrar;
  - anotar em "Para acompanhar" o cubo e a esfera da D-32, sem corrigir neste passo.
- **O que se achou:** a regra não deu sombra errada em 24 milhões de raios. A conferência das malhas **fica**, por um motivo que não é a regra: pular uma caixa pela distância calaria um vértice NaN e apagaria a sombra de um plano em grupo, cuja caixa já é errada (R6). A dos objetos soltos saiu.
- **Recusadas:** conferir também o tamanho na montagem (recomendada pelo agente); escrever só o limite; não parar no primeiro acerto quando houver cubo ou esfera.
- **Onde entra:** spec do passo 3: P5a, P6 e casos 6 a 9; `status.md`.

## D-35
**A P5 se divide em duas paradas, cada uma com seu commit (a pessoa, 2026-12-31).** P5a: as formas ganham `each_t`, sem mudar o resultado. P5b: a lista única por raio.
- **Condições (da pessoa):** a P5a não precisa trazer ganho, só não pode piorar mais de 3%; o ganho mínimo da P5 vale para o fim da P5b.
- **Onde entra:** spec do passo 3: P5a, P5b, "Previsão do ganho", "Como medir o tempo".

## D-36
**A sombra que para no primeiro acerto supõe que todo objeto tapa a luz por inteiro; o passo 4 revê a regra (a pessoa, 2026-12-31).**
- **Condição (da pessoa):** se o vidro deixar passar luz, essa regra muda, e o tempo final é medido de novo.
- **Onde entra:** `status.md`, "Para acompanhar", ligado ao passo 4; spec do passo 3: "Limites que ficam" e "Riscos".

## D-37
**A P1 ganha 9 conferências além dos 7 testes (a pessoa, 2026-12-31; opção recomendada pelo agente).**
- **Por quê:** o revisor da P1 plantou 44 erros diferentes dos 10 e 29 passaram pelos 228 testes. Cinco passavam também pela régua: identidade "quase igual", identidade conferida em parte, normal sem normalizar, grupo com escala e soma do determinante em outra ordem. A P3 mexe justamente no atalho da identidade, e um teste diz o que quebrou; a régua só diz que a imagem mudou.
- **Condições (da pessoa):**
  - na inversa, o esperado não sai do código testado. Escolhida a cópia congelada da conta, dentro do teste, porque ela diz qual matriz e qual número mudou; um hash só diria que mudou;
  - o que nem os testes nem a régua pegam vira atenção do revisor na parada certa;
  - é a última rodada de testes novos da P1. Só parar se um erro que ninguém pega mudar a imagem de uma das 12 cenas ou da `cena_video`. Nenhum mudou.
- **Contagem:** 237 da P1 à P5b e 239 da P6 em diante.
- **Recusadas:** só as 3 conferências do que nem a régua vê; nenhuma.
- **Onde entra:** spec do passo 3: P1, "Casos perigosos e testes", "Paradas" e "Critério de pronto".

## D-38
**O passo 6, a página web, sai do plano (a pessoa, 2026-12-31). O plano passa a ter cinco passos. Muda a D-2, a D-4 e a D-26.**
- **Por quê (da pessoa):** demoraria muito.
- **Consequências (da pessoa):**
  - a câmera que olha na direção do `up` fica como limite conhecido, sem passo;
  - o que estava ligado aos passos 5 e 6 fica só no 5.
- **O que muda nas decisões antigas:** da D-2, a ordem termina no passo 5; da D-4, a página sai do objetivo e dos limites; da D-26, cai a condição de o passo 6 resolver a câmera.
- **Só documentos:** nenhum código muda por esta decisão.
- **No `CLAUDE.md` (a pessoa, 2026-12-31; recomendação do agente):** sai a página, os passos vão de 1 a 5, e `src/scene.rs` fica congelado sem prazo.
- **Onde entra:** `plan.md`; `CLAUDE.md`; `status.md`, "Para acompanhar"; `handoff.md`.

## D-39
**`Canvas::new` quebra com mensagem clara quando largura x altura estoura 64 bits (a pessoa, 2026-12-31; achado do revisor da P2, recomendação do agente).**
- **Por quê:** a P2 tirou uma quebra que acontecia por acaso. Sem a conferência, o programa termina calado e grava uma imagem de 2x2.
- **Condições (da pessoa):** um teste para isso, e (0,0), (0,5) e (5,0) no teste dos tamanhos; provar que cada um falha sem a proteção dele.
- **Contagem:** 238 testes da P2 à P5b e 240 da P6 em diante; muda a da D-37.
- **Recusadas:** aceitar como limite conhecido; deixar a largura 0 sem teste.
- **Onde entra:** spec do passo 3: P2, casos 10 e 19, "Critério de pronto"; `src/canvas.rs`; `tests/speed_guard.rs`.

## D-40
**Objeto muito pequeno e cor NaN ou infinita ficam como limite conhecido, sem passo (a pessoa, 2026-12-31; recomendação do agente).** Eram do passo 6, que saiu (D-38).
- **Condição (da pessoa):** conferir, na spec do passo 5, se o CSG pode gerar pedaços pequenos.
- **Recusada:** pôr os dois no passo 5.
- **Onde entra:** `status.md`, "Para acompanhar"; `plan.md`, "Em aberto".

## D-41
**A P3 e a P4 são feitas numa rodada só, e a P7 e a P8 em outra (a pessoa, 2026-12-31).**
- **Por quê:** a pessoa não disse.
- **Condições (da pessoa):** cada mudança segue com o seu commit, e o "validado" vale para os commits do grupo. P5a, P5b, P6 e P9 continuam sozinhas.
- **O que não muda:** as conferências e o piso de ganho de cada mudança, na spec.
- **Onde entra:** spec do passo 3: "Paradas" e "Commits"; `status.md`; `handoff.md`.

## D-42
**NaN ou infinito no raio pode deixar de quebrar desde a P3: fica como limite aceito (a pessoa, 2027-01-01; achado do agente e do revisor, recomendação do agente).**
- **Por quê (do agente):** nenhuma cena da régua chega a isso, e cor inválida já dá aviso ao gravar a imagem.
- **Condições (da pessoa):** a spec traz os dois casos, a luz no infinito e o cubo ampliado sem luz, e diz quem avisa e quem não avisa. Barrar luz ou câmera inválida na entrada, uma vez por cena, fica anotado, sem código. O NaN contado como "atrás" vira atenção do revisor na P6.
- **Recusada:** passar direto só quando o raio tem números válidos; é uma conta a mais por raio.
- **Onde entra:** spec do passo 3: "O que não muda", "Limites que ficam" e "Paradas"; `status.md`, "Para acompanhar".

## D-43
**Três testes a mais, num commit próprio, antes da P5a (a pessoa, 2027-01-01; achado do revisor, recomendação do agente).**
- **Os três:** transform de um subgrupo; última linha da matriz; conta exatamente 0 na P4.
- **Por quê (do agente):** passavam pelos 238 testes e pela régua, e a P5b e a P6 mexem de novo nos grupos.
- **Condições (da pessoa):** cada teste falha com o erro dele plantado, e pelo motivo certo; nenhuma linha de `src/` muda.
- **Contagem:** 241 testes até a P5b e 243 da P6 em diante; muda a da D-39.
- **Recusada:** deixar só como atenção do revisor.
- **Onde entra:** spec do passo 3: casos 20 a 22, "Critério de pronto"; `tests/speed_guard.rs`; `CLAUDE.md`, linha dos testes.

## D-44
**Cada forma reserva na lista só os lugares que usa; uma tentativa só, ainda na P5a (a pessoa, 2027-01-01; opção recomendada pelo agente).**
- **Por quê:** a P5a dava o mesmo resultado, mas piorava a `librarian_measure` em +22,2% e, no bloco repetido, +24,4%, contra o limite de 3% da D-35. A `cena_video` não mudava: +0,4% e -0,3%. A causa provável era a lista: reservava 4 lugares de 696 bytes, para guardar 1 ou 2 acertos.
- **Condições (da pessoa):** as contas e a ordem não mudam; o tempo é medido antes do resto; se ainda piorar mais de 3%, parar sem tentar outra coisa.
- **Os testes do `each_t` entram na P5a, e não na P5b (a pessoa):** com valores fixos, porque `local_intersect` usa `each_t` e comparar um com o outro não basta; e um teste de que o acerto leva o objeto certo.
- **Resultado (2027-01-01):** ainda piora, +5,8% e +5,3%; aceito pela D-45. São quatro testes: 245 até a P5b e 247 da P6 em diante; muda a contagem da D-43.
- **Recusadas:** aceitar a piora até a P5b, que tira essa lista do render; juntar a P5a e a P5b num commit.
- **Onde entra:** spec do passo 3: P5a, "Casos perigosos e testes", "Critério de pronto"; `src/sphere.rs`, `src/cube.rs`, `src/plane.rs`, `src/triangle.rs`; `tests/speed_guard.rs`; `CLAUDE.md`, linha dos testes.

## D-45
**A P5a pode piorar cerca de 5% na `librarian_measure`: exceção ao limite de 3% da D-35, só nesta parada (a pessoa, 2027-01-01; opção recomendada pelo agente).**
- **Números,** contra a P4, com a reserva da D-44: `librarian_measure` +5,8% e, no bloco repetido, +5,3%; `cena_video` +0,5% e -0,2%.
- **Por quê (do agente):** o tempo está na lista de `local_intersect`, que a P5b tira do caminho do render; no ensaio, a P5 inteira deu -53% nesta cena. Investigar o resto seria trabalho num código que sai do render na parada seguinte.
- **Condição (da pessoa):** se a P5b não ganhar pelo menos 48% contra a P4 na `librarian_measure`, parar; a P5a volta para decisão junto com ela.
- **Recusadas:** juntar a P5a e a P5b num commit; investigar os 5% que sobram.
- **Onde entra:** spec do passo 3: "Previsão do ganho", "Como medir o tempo", "Critério de pronto"; `handoff.md`.

## D-46
**Os testes que faltam, A1 a A4, R7, R8 e R9, entram num commit só deles, antes da P6, em sessão nova (a pessoa, 2027-01-01; achado do revisor da P5b, recomendação do agente).**
- **O que são:** A1 a A4, na seção 7 do [relatório da P5b](../../reports/step-03/stop-5.md); R7, R8 e R9, na seção 9 do [relatório da P1](../../reports/step-03/stop-1.md).
- **Por quê (do agente):** o código não tem nenhum desses erros, mas só o comparador da P5b os pega, e ele não roda no CI. A P6 mexe nos mesmos grupos.
- **Contagem:** muda a da D-44, 245 e 247. O número novo sai na sessão dos testes.
- **Recusadas:** pôr os testes no commit da P5b; ficar sem eles e rodar o comparador em cada parada.
- **Onde entra:** spec do passo 3: "Casos perigosos e testes", "Commits"; `status.md`; `handoff.md`.

## D-47
**A malha mudada depois de montada pode perder a sombra, ou calar um NaN: limite aceito, com todos os casos escritos na spec (a pessoa, 2027-01-01; achado do agente e do revisor da P6, recomendação do agente).**
- **O que é:** a P6 confere a malha uma vez, ao montar, e depois pula a caixa dela pela distância. Quem muda a malha sem remontar engana a conferência. Os casos estão na seção 8 do [relatório da P6](../../reports/step-03/stop-7.md).
- **Por quê (do agente):** ver a mudança pediria percorrer a malha a cada raio, e nenhum programa do repositório muda uma malha depois de montada.
- **O jeito certo de mudar:** montar de novo o grupo mexido e todos os que o contêm, de dentro para fora.
- **Junto, a conferência mais estreita da P6:** malha com coordenada acima de 10 perde parte do ganho, sem mudar a resposta. Com o limite em 10 mil, um triângulo de milhares de unidades perdia a sombra que a P5b dava.
- **Recusada agora:** fechar os campos de `Groups`, porque muda a API e testes antigos. **Volta como pergunta obrigatória da spec do passo 5** (a pessoa).
- **Onde entra:** spec do passo 3: P6, "O que não muda", "Limites que ficam"; `status.md`, "Para acompanhar"; `src/groups.rs`, comentários de `trusted_parts` e de `TRUSTED_SIZE`.

## D-48
**Objeto com transform sem inversa deixa de quebrar no raio de sombra quando outro objeto já tapa a luz: terceira exceção ao "nada muda" (a pessoa, 2027-01-01; achado na caça da P6, recomendação do agente).**
- **Por quê (do agente):** é a lógica da D-34. Se algo já tapa a luz, o ponto está na sombra, e o objeto seguinte nem é visitado. Com a luz livre, continua quebrando.
- **Números:** 74649 e 75119 raios, em cerca de 15,4 milhões por semente.
- **Recusada:** visitar todos os objetos só para conferir, porque desfaz o ganho da P6.
- **Onde entra:** spec do passo 3: "O que não muda".

## D-49
**Os testes que faltam na sombra entram num commit só deles, depois da P6 e antes da P7 (a pessoa, 2027-01-01; recomendação do agente).**
- **São oito erros:** os sete que só a caça da P6 pega, e o limite de 10 trocado por 10 mil. Os sete: `<` por `<=` na luz; `>` por `>=` no ponto; caixa pulada sem folga; NaN contado como "atrás"; o último `t` decidindo; conferência sem ver o transform do triângulo, e o do subgrupo.
- **Por quê (do agente):** a caça não roda no CI.
- **Condições (da pessoa):** nenhuma linha de `src/`; valores fixos, vindos da geometria; cada teste falha com o erro dele plantado, pelo motivo certo; a cópia sem erro roda antes; uma rodada de correção, que o revisor relê.
- **Recusada:** deixar só com a caça.
- **Resultado:** sete testes, 261 no total. A condição dos valores da geometria não vale para o limite de 10 (D-50).
- **Onde entra:** spec do passo 3: "Casos perigosos e testes", "Commits"; `tests/`; `CLAUDE.md`, linha dos testes.

## D-50
**O teste do limite de 10 entra como comparação: a malha responde igual ao mesmo triângulo solto (a pessoa, 2027-01-01; opção recomendada pelo agente).**
- **Por quê (da pessoa):** ele guarda a resposta de hoje, não a da geometria. A exigência de valor geométrico, da D-49, não valia para esse caso.
- **Números:** o limite de 10 mil muda a resposta em 461 raios, de 2,56 bilhões, e nos 461 a conta exata nega a sombra. O limite protege a imagem idêntica, não uma sombra certa.
- **Dois erros parecidos ainda passam pelos testes** e ficam como atenção do revisor na spec do passo 5 (a pessoa): limite de 100 ou de 1000; e transform que tem inversa aceito no lugar da identidade. **Desde a D-54, ficam ligados ao passo 4.**
- **Recusada:** tirar o teste e deixar o limite de 10 sem proteção no CI.
- **Onde entra:** spec do passo 3: "Casos perigosos e testes", caso 40; `status.md`, "Para acompanhar"; `tests/speed_guard.rs`, comentário do teste.

## D-51
**O limite perto de zero da inversa ganha teste, num commit só dele, depois da P8 e antes da P9 (a pessoa, 2027-01-02; recomendação do agente).**
- **Por quê (do agente):** três erros no limite passam pelos testes e pelo portão: só o zero exato quebrar, `<=` no lugar de `<`, e limite dez vezes maior. Só a comparação da P7 pega, e ela não roda no CI. Desde a P7, o limite está em dois lugares, `is_invertible` e `inverse`, e um pode mudar sem o outro.
- **Condições (da pessoa):** nenhuma linha de `src/`; os dois lugares, com determinante positivo e negativo, logo abaixo, em cima e logo acima do limite; o comentário diz que o teste guarda o limite de hoje; os três erros plantados em cada lugar, um por vez, pegos pelo motivo certo; uma rodada de correção, que o revisor relê.
- **Segunda rodada (a pessoa, 2027-01-02):** a primeira correção deixava passar o limite relativo à escala. Entrou a matriz com um eixo esticado e outro encolhido. Variante nova que ainda passe só é anotada, a não ser que mude a imagem de uma das 12 cenas ou da `cena_video`.
- **Resultado:** um teste, 262 no total, 24 erros pegos. Duas variantes ainda passam, sem mudar imagem: limite que diminui em objeto pequeno, e inclinação acima de 1e6 recusada.
- **Recusada:** deixar só como atenção do revisor.
- **Onde entra:** spec do passo 3: "Casos perigosos e testes", "Commits"; `tests/`; `CLAUDE.md`, linha dos testes.

## D-52
**O portão mais lento por causa da P8 é aceito (a pessoa, 2027-01-02; medido pelo agente).**
- **Por quê (da pessoa):** o ganho vale em todo render, e a espera é de segundos. Na medida, a P8 deixa o render cerca de 14% mais rápido nas duas cenas.
- **Números:** o portão inteiro, do zero, foi de 15,5 para 24,4 s com 24 threads, e de 24,8 para 47,3 s preso a 4. Ele compila duas vezes.
- **Onde entra:** spec do passo 3: "Limites que ficam".

## D-53
**O sinal e os bits de dentro de um NaN podem mudar na inversa, desde a P7: fica como limite aceito (a pessoa, 2027-01-02; achado do revisor).**
- **Por quê (da pessoa):** só acontece com entrada já estragada, e nada em `src/` olha o sinal do NaN. Além disso, ele fica no mesmo lugar, e o Rust não garante esses bits.
- **Números:** 3532815 de 10,08 milhões de matrizes com NaN e infinito juntos. Nenhum número válido mudou, em 90,7 milhões.
- **Onde entra:** spec do passo 3: "O que não muda", quarta exceção; "Limites que ficam".

## D-54
**Os onze erros que ainda passam pelos 262 testes vão para "Para acompanhar": os da sombra ficam ligados ao passo 4, e os outros, ao passo 5 (a pessoa, 2027-01-02).**
- **Números:** plantados de novo na P9, um por cópia do `12505ff`. Oito são da sombra; três, da ordem dos acertos e da cor. O código não tem nenhum.
- **O que muda:** o limite de 100 ou de 1000 e o transform com inversa, que a D-50 ligava ao passo 5, são da sombra e passam ao passo 4.
- **Onde entra:** `status.md`, "Para acompanhar"; `plan.md`, passos 4 e 5; spec do passo 3, "Limites que ficam".
