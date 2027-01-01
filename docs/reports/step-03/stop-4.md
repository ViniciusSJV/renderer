# Passo 3, Parada 4: P5a

**Data:** 2027-01-01. **Estado:** validada em 2027-01-01.
**Escopo:** só a P5a da [spec](../../plan/spec-03-speed.md). A P5b não começou.

Legenda: **[verificado]** li ou executei nesta sessão; **[leitura]** interpretação minha; **[previsão]** escrito antes de medir.

## 1. Resumo
**O que preocupa**
- **O revisor achou testes meus que aprovavam código errado** (seção 19). O principal: `each_t` podia calar todo `t` negativo nas seis formas, e os 245 testes passavam. O código nunca teve esse erro. Corrigi os testes, e os erros dele agora são pegos, **mas ele não releu a correção.** A pessoa validou assim; reler é a primeira tarefa do revisor da P5b.
- **A `librarian_measure` piora cerca de 5%** (+5,8% e +5,3%), aceito só nesta parada (D-45). Se a P5b não ganhar 48% contra a P4, a P5a volta para decisão.
- **Um teste perde força no passo 5:** o do raio que erra a lateral do cone só pega o erro porque a tampa do cone é maior do que devia, um defeito conhecido. Está escrito no teste.
- **Alguns erros continuam sem teste,** fora do que os testes novos prometem. Lista na seção 19.
- **Só Windows.**

**O que está bom:** no código final, 245 testes, portão com 12 `identica`, contagem da malha igual e os 8 hashes da P4. 63 erros plantados, 63 pegos pelos testes. `src/` é o mesmo que foi medido na seção 13.

**As seções 3 a 12 são da primeira rodada;** 13 a 16, da segunda; 17 a 22, da última, a que vale.

## 2. Ponto de partida

| O quê | Esperado | Achado |
|---|---|---|
| Ramo e commit | `enki`, `00b742e` | iguais, também no remoto |
| Árvore | limpa | limpa |
| CI de `00b742e` | verde em Linux e Windows | verde nos 6 jobs, run 53188857937, conferido com `ci-green.js` |
| Ferramentas | Rust 1.98.1 | Rust 1.98.1, Node 24.19.0 |

Tudo [verificado].

## 3. O que mudou

| Arquivo | O que mudou |
|---|---|
| `src/object.rs` | `each_t` no trait, e em `Object`, que repassa para a forma |
| `src/sphere.rs`, `src/plane.rs`, `src/cube.rs`, `src/triangle.rs` | a conta foi para `each_t`; `local_intersect` chama `each_t`, junta e ordena |
| `src/plane.rs` | `if !(direcao.abs() < EPSILON)`: o NaN continua saindo |
| `src/triangle.rs` | o `count!` foi junto com a conta (D-30) |
| `src/cone.rs`, `src/cylinder.rs` | a lateral em `each_side`, que diz se as tampas ainda são testadas; `local_intersect` ordena a lateral e só depois põe as tampas |

Diferenças para o protótipo: os comentários com a origem; na esfera, `return` no lugar de um bloco vazio. No cubo, a lista temporária dos três eixos virou vetor fixo, como no protótipo.
`src/world.rs`, `src/groups.rs`, `tests/` e `caps/` não mudaram. Nada no render chama `each_t` direto; ele passa por dentro de `local_intersect`.

## 4. Previsão e resultado
Previsão escrita às 16:41, antes de mudar `src/`: [forecast-p5a.json](forecast-p5a.json), sha256 `ebd9a37540d5...`.

- **Testes:** `cargo test --locked`: 241 passam, 0 falham, sem avisos. [verificado]
- **Portão:** `node tools/enki/gate-run.js`, sem previsão, depois do revisor e no código final: saída 0, APROVADO, 12 `identica`, medida nova. Fontes: sha256 `4a8ef1a7aa03...`. [verificado]
- **Tempo:** a previsão era não piorar mais de 3%. **Errou** na `librarian_measure` (seção 8).

**Contagem da malha 64x64** [verificado]. As duas imagens têm o mesmo sha256, `640dc34ef3e5...`.

| | P4 | P5a | Tabela da spec |
|---|---:|---:|---|
| Inversas | 25856 | 25856 | igual |
| Grupos | 280884 | 280884 | igual |
| Caixas | 280884 | 280884 | igual |
| Objetos em grupo | 160085 | 160085 | igual |
| Triângulos | 160085, em `local_intersect` | 160085, em `each_t` | igual |
| `is_shadowed` | 5187 | 5187 | igual |
| `shade_hit` | 5694 | 5694 | igual |
| `color_at` | 5853 | 5853 | igual |

## 5. Os hashes, lado a lado
`local_same.rs`, sem mudar uma linha, 1 milhão de raios por caso, em cópias com `target` próprio. [verificado]

| Caso | P4 | P5a | Acertos | NaN | Quebras | Fora de ordem |
|---|---|---|---:|---:|---:|---:|
| 0 esfera | `f49a2f7c32fcfdc1` | `f49a2f7c32fcfdc1` | 263652 | 0 | 440172 | 0 |
| 1 plano | `036c1bf691a1e1a3` | `036c1bf691a1e1a3` | 750385 | 43578 | 0 | 0 |
| 2 cubo | `1a1cbf22fe427ce1` | `1a1cbf22fe427ce1` | 667912 | 0 | 113 | 0 |
| 3 cilindro aberto | `9e9be6ebcbef48d2` | `9e9be6ebcbef48d2` | 603088 | 0 | 0 | 0 |
| 4 cilindro fechado | `14fb704e226e0d85` | `14fb704e226e0d85` | 271245 | 0 | 0 | 41209 |
| 5 cone aberto | `1c574f89a7d270ab` | `1c574f89a7d270ab` | 731825 | 3031 | 0 | 0 |
| 6 cone fechado | `e93f9696447da2ac` | `e93f9696447da2ac` | 246495 | 3032 | 0 | 42031 |
| 7 triângulo | `93d087bb2a2a669a` | `93d087bb2a2a669a` | 226958 | 179973 | 0 | 0 |

Acertos, NaN, quebras e listas fora de ordem também são iguais na P4 e na P5a. "Fora de ordem" é o comportamento de hoje: a tampa entra depois da lateral.

**Três sondas minhas, a mais,** descartáveis [verificado]:

| Sonda | O que olha | P4 contra P5a |
|---|---|---|
| larga | 6 milhões de raios: limites infinitos, NaN ou trocados, abertos com limite, raio quase paralelo; e se o objeto do acerto é o certo | 6 hashes iguais |
| rasante | 2 milhões de raios na quina das tampas, onde o arredondamento decide: cilindro `8d63c3ebe8f453ee`, cone `31e306dffea18dd8` | iguais |
| `each_t` | 6 milhões de raios: `each_t` entrega os mesmos `t` de `local_intersect`, bit a bit, sem olhar a ordem | só existe na P5a: 0 diferentes |

## 6. Erros replantados
Um por vez, em quatro cópias. Cada cópia rodou antes sem erro nenhum: 241 testes, todos os hashes iguais. Em cada rodada, o roteiro conferiu a linha `Compiling renderer` nas duas compilações e que o arquivo voltou ao original. [verificado]

| Erro | Testes que falham, de 241 | `local_same.rs` |
|---|---:|---|
| **R4 da P1: tampas do cone com o raio sobre a lateral** | **0** | **caso 6 muda** |
| Cone: tampas quando o raio erra a lateral | 0 | caso 6 muda |
| Cone: tampas sempre testadas | 0 | caso 6 muda |
| Cone: tampas ordenadas junto com a lateral | 0 | caso 6 muda |
| Cone: tampa de cima antes da de baixo | 0 | caso 6 muda |
| Cone: `t` do raio paralelo à lateral perdido | 2 | casos 5 e 6 mudam |
| Cilindro: raio paralelo ao eixo sem tampas | 1 | caso 4 muda |
| Cilindro: tampas ordenadas junto com a lateral | 0 | caso 4 muda |
| Cilindro: tampa de cima antes da de baixo | 0 | caso 4 muda |
| **Cilindro: tampas quando o raio erra a lateral** | **0** | **não vê; a sonda rasante vê:** `cc1585e500bc437b` |
| Plano com `>= EPSILON` | 1, o do NaN | caso 1 muda |
| Cubo calando o NaN | 0 | caso 2 muda |
| Esfera só com o primeiro `t` | 13 | caso 0 muda |
| Esfera sem o `t` negativo | 4 | caso 0 muda |
| Erro 6 da P1: normal suave trocada | 1 | não vê, só olha `t` |
| **Cone: `each_t` ignora o aviso das tampas** | **0** | **não vê; a sonda `each_t` vê:** 6811 raios |
| Cilindro: `each_t` ignora o aviso das tampas | 0 | não vê; minhas sondas também não. O revisor achou o raio, e eu reproduzi (seção 7) |
| `Object::each_t` do cilindro vazio | 0 | não vê; a sonda `each_t` vê: 91187 raios |
| Contador do triângulo retirado | não rodei os testes | só a contagem vê: a linha some |

Dos outros erros da P1, só estes tocam as formas; os demais ficam em `world.rs`, `groups.rs`, `intersection.rs`, `matrix.rs` e `camera.rs`, que não mudaram. [leitura]

**Onde a previsão errou:** eu dizia que testar as tampas fora de hora no cilindro mudaria o caso 4. Não muda.

## 7. Revisão separada
Outro agente, em cópias, sem ter participado. **Não achou nenhuma entrada em que a P5a responda diferente da P4.** O que segue foi executado **por ele**; (*) eu também reproduzi.

**Procede**

| | Achado | O que foi feito |
|---|---|---|
| A (*) | O erro "`each_t` do cilindro ignora o aviso" tem efeito: cilindro fechado de -1 a 0,5, com um raio na quina da tampa. `each_t` entrega `t` = 3; o certo é nada. O código da P5a dá nada, nos dois caminhos | seção 6 corrigida; decisão 2 |
| B | O `local_same.rs` não vê o objeto do acerto: material ou normais trocados passam | escrito na seção 1; decisão 2 |
| C (*) | O comentário de `src/object.rs:17-18` dizia que o render não usa `each_t`. Usa, por dentro de `local_intersect` | comentário corrigido |
| D (*) | Seis citações de linha do `status.md` ficaram vencidas | corrigidas. As do mapa ficam: ele descreve um commit antigo |
| E | O tempo de CPU que o contador do triângulo mostra não inclui mais montar e ordenar a lista. A contagem é a mesma | registrado: não comparar esse tempo entre P4 e P5a |
| F | O trait ganhou um método genérico obrigatório: quem o implementasse fora daqui deixaria de compilar. Aqui ninguém faz isso | registrado |
| G | Este relatório não tinha `ARQUIVO:linha` | seção 10 |

**Tentou e não procede**
- Cone e cilindro fechados, tampas, ordem da lista, raio paralelo e quase paralelo, NaN, infinito e -0, nas seis formas: 283 milhões de raios, 0 diferenças em `t`, ordem, quebra e objeto.
- NaN no plano: 143555 listas com NaN, iguais nas duas.
- 60 mil mundos, 6 milhões de raios: 0 diferenças na cor.
- Triângulo suave, 300 mil raios: 0 diferenças.

**Erros que ele plantou:** 49. O R4 deu o mesmo que aqui. Passam pelos 241 testes e pelo `local_same.rs`, além dos da seção 6: objeto do acerto com material ou normais trocados; esfera que ignora `radius` ou `origin`; cubo que ignora `radius.x`; aresta do triângulo e limite exato do plano (`<` por `<=`); cone sem a troca de `t0` e `t1`, que é inofensivo. O código da P5a não tem nenhum deles.

**Não conferiu:** tempo, portão, CI, Linux.
**Corrigido depois dele:** só o comentário de `src/object.rs`, o `status.md` e este relatório. Testes, portão e hashes rodaram de novo depois; a contagem e os erros plantados, não, porque nenhuma conta mudou.

## 8. Tempo de render
Ryzen 9 9900X, 24 threads, Windows 11, Rust 1.98.1. Gravação pausada, revisor encerrado, uma medida por vez, 5 rodadas em rodízio com a ordem invertida a cada rodada. `render_ms`, em ms. [verificado]

| Cena | Versão | As 5 rodadas | Mediana | Total: mediana | Diferença contra a P4: mediana (menor a maior) |
|---|---|---|---:|---:|---:|
| `cena_video` 1920x1080, bloco 1 | P4 | 1678 1707 1689 1699 1670 | 1689 | 1905 | |
| | P4, controle | 1700 1676 1676 1691 1671 | 1676 | 1884 | -0,5% (-1,8 a +1,3) |
| | P5a | 1697 1667 1695 1693 1681 | 1693 | 1903 | +0,4% (-2,4 a +1,1) |
| `cena_video` 1920x1080, bloco 2 | P4 | 1709 1696 1678 1690 1697 | 1696 | 1899 | |
| | P4, controle | 1694 1685 1709 1698 1689 | 1694 | 1902 | -0,5% (-0,9 a +1,9) |
| | P5a | 1713 1712 1672 1679 1691 | 1691 | 1898 | -0,3% (-0,6 a +1,0) |
| `librarian_measure` 3840x2160, bloco 1 | P4 | 1544 1663 1633 1638 1602 | 1633 | 1746 | |
| | P4, controle | 1579 1562 1686 1585 1844 | 1585 | 1698 | +2,3% (-6,0 a +15,1) |
| | **P5a** | 2108 2031 1810 2030 1650 | 2030 | 2144 | **+22,2%** (+3,0 a +36,6) |
| `librarian_measure` 3840x2160, bloco 2 | P4 | 1701 1577 1629 1596 1673 | 1629 | 1741 | |
| | P4, controle | 1609 1629 1680 1726 1654 | 1654 | 1766 | +3,1% (-5,4 a +8,1) |
| | **P5a** | 1704 2118 2026 2004 2038 | 2026 | 2139 | **+24,4%** (+0,2 a +34,3) |

- **O bloco foi repetido uma vez,** pela regra da spec: a mediana passou de +3% e o controle variou mais que isso. Repetiu-se.
- **Não é ruído:** a P5a perde nas 10 rodadas, e a mediana do controle fica entre +2,3% e +3,1%.
- Os PNG das três versões são iguais em todas as rodadas.

**De onde deve vir** [leitura]

| Lista de `local_intersect` | P4 | P5a |
|---|---:|---:|
| Esfera, 2 acertos: lugares reservados | 2 | 4 |
| Plano, 1 acerto: lugares reservados | 1 | 4 |

Os lugares são [verificado]; cada um tem 696 bytes, porque o acerto copia o objeto inteiro. A `librarian_measure` só tem planos e esferas, com raios que quase sempre acertam algo. Na `cena_video`, a maioria dos testes é de triângulo que erra, e lista vazia não reserva nada. A spec já listava este risco: "a lista das formas cresce de outro jeito".

## 9. Decisões da primeira rodada (respondidas na D-44)

### Decisão 1. A piora da `librarian_measure`
- **O que é:** a P5a dá o mesmo resultado, mas gasta mais tempo reservando espaço na lista. A P5b tira essa lista do caminho do render.
- **Analogia:** pedir uma caixa de quatro lugares para levar uma garrafa. A garrafa chega igual, mas a viagem custa mais.
- **Opções:**
  - (a) reservar só os lugares que a forma pode usar, ainda na P5a, e medir de novo. São poucas linhas em `local_intersect`; a conta não muda. Custa refazer testes, hashes, revisor, portão e um bloco com a gravação pausada. Pode não resolver: a causa ainda é suposição.
  - (b) aceitar a piora, porque a P5b deve apagá-la. No ensaio, a P5 inteira deu -53% nesta cena. Troca a sua condição da D-35, e fica um commit mais lento no histórico.
  - (c) juntar P5a e P5b num commit só. Desfaz a D-35.
- **Recomendo (a):** mantém a sua condição e testa a suposição.

### Decisão 2. `each_t` sem teste no repositório
Só depois da 1. Proponho dois testes na P5b: `each_t` igual a `local_intersect` nas seis formas, com o raio da quina do revisor; e o acerto levando o objeto certo. A contagem da spec subiria de 241 para 243 na P5b.

## 10. O que você valida
Nada ainda: a parada espera a decisão da seção 14. Para olhar o código:

| Abra | O que deve aparecer | O que significa se bater |
|---|---|---|
| `src/plane.rs`, `each_t` | `if !(local_ray.direction.y.abs() < EPSILON)` | o plano não cala o NaN |
| `src/cone.rs:49` e `src/cylinder.rs`, `each_side` | as mesmas contas de antes; `false` onde a lista voltava sem tampas | as tampas só entram na hora certa |
| `src/triangle.rs:47` | `crate::count!()` no começo de `each_t` | conta a mesma coisa |
| `git status` | sete arquivos de `src/` e `docs/` | `world.rs` e `groups.rs` não mudaram |

**Executado por mim:** CI (consulta), testes, portão, contagem, hashes, sondas, erros da seção 6, casos (*) e tempo.
**Executado só pelo revisor:** o resto da seção 7.
**Só lido:** o protótipo; a causa da piora; que os outros erros da P1 não tocam as formas. **Ninguém conferiu:** o Linux.

## 11. Tempo gasto
Das 16:40 às 17:01: cerca de 8 minutos do revisor e 2 minutos de medida, em dois blocos.

## 12. Commit, quando a decisão 1 estiver resolvida
Arquivos: as seis formas, `src/object.rs` e `docs/`.
```
Passo 3, P5a: as formas entregam cada t sem lista, com o mesmo resultado (D-35)
```
Não proponho commitar como está.

## 13. Segunda rodada: a reserva da lista (D-44)
**O que mudou:** só `local_intersect` em `src/sphere.rs:33-43`, `src/cube.rs`, `src/plane.rs` e `src/triangle.rs`. No primeiro acerto, a esfera e o cubo reservam 2 lugares; o plano e o triângulo, 1. Quem erra não reserva nada, como na P4. Cone e cilindro não mudaram: já reservavam 4 na P4. Nenhuma conta e nenhuma ordem mudou.

Previsão, escrita antes de medir: [forecast-p5a-b.json](forecast-p5a-b.json), sha256 `2e5738a87ab1...`. **Errou:** dizia que a `librarian_measure` voltaria para dentro de 3%.

| Conferência | Resultado |
|---|---|
| `cargo test --locked` | 241 passam, 0 falham, sem avisos |
| `local_same.rs` | os 8 hashes da seção 5, iguais aos da P4 |
| Sondas larga, rasante e `each_t` | iguais, como na seção 5 |
| Lugares reservados, acertando e errando, nas seis formas | iguais aos da P4 |

Tudo [verificado].

**Tempo** [verificado]. Mesma máquina e mesmo roteiro da seção 8, com a gravação pausada.

| Cena | Versão | As 5 rodadas | Mediana | Total: mediana | Diferença contra a P4: mediana (menor a maior) |
|---|---|---|---:|---:|---:|
| `cena_video` 1920x1080, bloco 1 | P4 | 1694 1701 1696 1686 1697 | 1696 | 1903 | |
| | P4, controle | 1673 1682 1681 1681 1692 | 1681 | 1887 | -0,9% (-1,2 a -0,3) |
| | P5a | 1703 1711 1705 1699 1690 | 1703 | 1911 | +0,5% (-0,4 a +0,8) |
| `cena_video` 1920x1080, bloco 2 | P4 | 1690 1685 1703 1733 1711 | 1703 | 1909 | |
| | P4, controle | 1704 1682 1679 1691 1680 | 1682 | 1889 | -1,4% (-2,4 a +0,8) |
| | P5a | 1707 1714 1699 1692 1699 | 1699 | 1906 | -0,2% (-2,4 a +1,7) |
| `librarian_measure` 3840x2160, bloco 1 | P4 | 1619 1652 1520 1643 1608 | 1619 | 1734 | |
| | P4, controle | 1668 1706 1648 1645 1544 | 1648 | 1761 | +3,0% (-4,0 a +8,5) |
| | **P5a** | 1677 1699 1651 1738 1869 | 1699 | 1819 | **+5,8%** (+2,8 a +16,2) |
| `librarian_measure` 3840x2160, bloco 2 | P4 | 1632 1569 1695 1651 1597 | 1632 | 1745 | |
| | P4, controle | 1654 1604 1750 1639 1741 | 1654 | 1768 | +2,2% (-0,7 a +9,0) |
| | **P5a** | 1663 1745 1736 1738 1755 | 1738 | 1852 | **+5,3%** (+1,9 a +11,3) |

- O bloco foi repetido uma vez, pela regra da spec. Os PNG são iguais nas três versões.
- **A medida desta cena é ruidosa.** A P5a perde da P4 em 10 das 10 rodadas. Juntando as 20 medidas da P4, com o controle, contra as 10 da P5a: +5,7%. Mas, rodada a rodada contra o controle, a mediana é +0,5% e +0,8%. O critério é contra a P4, e por ele não passa.

**A causa:** a única diferença entre as duas rodadas é a reserva, e a piora caiu de 22 a 24% para 5 a 6%. Isso confirma a lista como causa da maior parte. Para o resto, [leitura]: a lista agora nasce vazia e cresce no primeiro acerto, com uma conferência a cada `t`; antes, nascia pronta. Não medi isso.

## 14. Decisão sobre os 5% que sobram (respondida: (a), D-45)
- **O que é:** esse tempo está na lista de `local_intersect`, que a P5b tira do caminho do render. No ensaio, a P5 inteira deu -53% nesta cena contra a P4.
- **Analogia:** um desvio de obra que custa um minuto a mais até a ponte nova abrir.
- **Opções:** (a) aceitar os cerca de 5% só nesta parada; a P5b continua obrigada ao piso de -48% contra a P4, e o limite de 3% da D-35 ganha essa exceção. (b) Juntar P5a e P5b num commit: o histórico não guarda o ponto lento, mas a mudança fica maior para revisar e a D-35 se desfaz. (c) Investigar o resto: mais tentativas e mais pausas, num código que sai do render na parada seguinte.
- **Recomendo (a).** Antes do commit, faço o que falta: os testes do `each_t`, as conferências no código final e o revisor.

## 15. O que foi executado, o que foi lido e o tempo gasto
**Executado na segunda rodada:** testes, hashes, sondas, lugares reservados e tempo. **Só lido:** a causa do que sobra. **Não feito:** testes novos, portão, contagem, R4 e revisor com a reserva; Linux.
**Tempo:** das 17:09 às 17:13, com 2 minutos de medida.

## 16. Commit
O da seção 12, só depois da decisão e do que falta. Entram também `tests/speed_guard.rs` e `CLAUDE.md`, com os testes novos. Não proponho commitar como está.

## 17. Os quatro testes novos
`tests/speed_guard.rs`, do comentário "Passo 3 (D-44): daqui ao fim" em diante. A contagem vai de 241 para 245, e para 247 da P6 em diante. Os `t` esperados são números fixos, na ordem, conferidos por três caminhos: `each_t` da forma, `each_t` de `Object` e `local_intersect`.

| Teste | O que confere |
|---|---|
| `each_shape_gives_every_t_in_the_expected_order` | as seis formas: de frente, de dentro, por trás, tangente e fora; tampas; arestas do triângulo; limite do plano; NaN |
| `a_cone_tests_its_caps_only_when_the_side_math_reaches_the_end` | raio sobre a lateral e raio que a erra: nenhum acerto |
| `a_ray_that_misses_the_cylinder_side_never_touches_its_caps` | o raio da quina: nenhum acerto |
| `a_hit_carries_its_own_object_with_material_and_normals` | material, transform, limites, raio, origem e normais suaves do acerto |

**Um caso não usa número fixo:** o raio paralelo à lateral do cone compara `each_t` com a lista. O `t` de hoje ali é errado (defeito conhecido, passo 5): dá 1,25, e a geometria dá 2,5. Um número fixo gravaria o erro como certo.

**Os quatro erros que escapavam** [verificado]. Cada um derruba um teste só, e a mensagem mostra o motivo:

| Erro | Teste que falha | Mensagem |
|---|---|---|
| Cone: `each_t` ignora o aviso das tampas | o do cone | `raio sobre a lateral: each_t da forma left: [-2.0, 0.0] right: []` |
| Cilindro: `each_t` ignora o aviso das tampas | o da quina | `quina da tampa: each_t da forma left: [3.0] right: []` |
| Cilindro: tampas quando o raio erra a lateral | o da quina | `quina da tampa: each_t da forma left: [3.0] right: []` |
| `Object::each_t` do cilindro vazio | o das seis formas | `cilindro, lateral: each_t de Object left: [] right: [4.0, 6.0]` |

O segundo e o terceiro dão a mesma mensagem. O que os separa é o `local_intersect`, que só o terceiro muda.

## 18. Conferências no código final
| Conferência | Resultado |
|---|---|
| `cargo test --locked` | 245 passam, 0 falham, sem avisos |
| Portão, sem previsão | saída 0, APROVADO, 12 `identica`, medida nova; fontes `ea174e0c2d9b...` |
| Contagem da malha 64x64 | as 8 linhas da seção 4, iguais; imagem `640dc34ef3e5...` |
| `local_same.rs` | os 8 hashes da seção 5, iguais aos da P4 |
| R4 da P1 | muda o hash do cone fechado, e só ele. **Agora um teste também pega** |
| Erros plantados | 63, todos pegos pelos testes: 34 meus e 29 a partir dos achados do revisor. A cópia sem erro deu 245 em cada pasta, e toda rodada recompilou |

Tudo [verificado]. Os hashes do R4 rodaram antes do último ajuste nos testes; `src/` não mudou desde então.

**Dois tropeços meus:** usei raio 1, o valor padrão, no eixo x do cubo, e o erro "ignora `radius.x`" passava; corrigi antes do revisor. E o roteiro dos erros parou numa das seis pastas, por uma troca ambígua; rodei depois os 4 que faltaram.

## 19. Revisão da reserva e dos testes
Outro agente, em cópias. O que segue foi executado **por ele**; (*) eu também reproduzi.

**Reserva: nenhum achado.** 383 milhões de raios, P4 contra P5a: 0 diferenças em `t`, ordem, cor e ambiente do objeto, e quebra.

**Testes: procede**

| | Achado | O que foi feito |
|---|---|---|
| A (*) | Nenhum caso esperava `t` negativo | casos de dentro e por trás nas seis formas |
| B (*) | `each_t` do cone calado no raio paralelo à lateral | caso novo, contra a lista |
| C (*) | "O objeto inteiro" tinha campos no valor padrão: raio da esfera e origem do cubo, cilindro e cone | nenhum fica no padrão |
| D (*) | Limite do plano conferido de um lado só | caso logo abaixo do limite |
| E (*) | Cone sem caso fora dos limites | casos acima e abaixo, também no cilindro |
| F | O raio que erra a lateral do cone só tem força por causa da tampa errada de hoje | comentário no teste; vale para o passo 5 |
| G | Na conta exata, o raio da quina toca a quina por um fio: o `[]` é a resposta da conta da P4, não da geometria | comentário no teste |

**Tentou e não procede**
- Valor fixo errado: refez todos à mão e na P4; certos.
- Defeito conhecido gravado como certo: nenhum. A ordem das tampas fora de ordem está fixada; se o passo 5 a mudar, o teste muda junto.
- Falha por arredondamento: também passam em `--release`. No Linux, só o CI prova.

**Erros que ele plantou:** 172; 116 pegos e 56 não, antes da correção:
- **18 por falha dos testes novos.** Plantei a lista de novo, separando alguns por lugar: todos pegos.
- **12 não mudam a lista:** sobretudo as variações da reserva, que só mudam o tempo.
- **26 fora do que os testes prometem.** Desses, a correção passou a pegar 3: plano que cala `t` = 0 e cone fora dos limites (2). **Os outros continuam sem teste** [leitura], entre eles: esfera que ignora `radius` na conta, que já é um defeito conhecido; limites exatos do cubo, do determinante do triângulo e do `a` = 0; `origin` usada na conta de formas que hoje a ignoram. O `local_same.rs` e a régua seguem como segunda rede.

**Não conferiu:** tempo, portão, contagem, `local_same.rs`, CI, Linux, e a correção dos testes.

## 20. O controle sempre mais lento
Só lido, sem medir. **A posição pode explicar, mas não está provado:** no roteiro, o controle roda sempre no meio, e a P4, sempre numa ponta. Inverter a ordem não compensa isso. A spec, em "Como medir o tempo", diz como evitar antes da P7: as 6 ordens possíveis, em 6 rodadas.

## 21. Decisão (respondida: (a))
A condição do commit não foi cumprida ao pé da letra: o revisor achou testes que aprovavam código errado. Corrigi, e os erros dele são pegos, mas quem conferiu fui eu.
- **(a)** Validar assim. **(b)** O revisor relê só os testes corrigidos antes.
- **Recomendo (a):** `src/` não mudou, e cada erro dele foi plantado de novo e pego.

## 22. Tempo gasto e commit
**Executado por mim:** seções 17 e 18 e os casos (*). **Executado só pelo revisor:** o resto da seção 19. **Só lido:** seção 20. **Ninguém conferiu:** o Linux.
**Tempo:** das 17:15 às 17:34, cerca de 10 minutos do revisor.

Arquivos: as seis formas, `src/object.rs`, `tests/speed_guard.rs`, `CLAUDE.md` e `docs/`.
```
Passo 3, P5a: as formas entregam cada t sem lista, com o mesmo resultado (D-35)
```
O estado e a passagem para a P5b entram no mesmo commit, depois do "validado".
