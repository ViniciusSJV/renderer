# Passo 3, Parada 6: os testes que faltavam (D-46)

**Data:** 2027-01-01. **Estado:** validada em 2027-01-01.
**Escopo:** só os testes de A1 a A4, R7, R8 e R9, sobre a P5b (`781ed01`). Nenhuma linha de `src/`. A P6 não começou.

Legenda: **[verificado]** li ou executei nesta sessão; **[leitura]** interpretação minha; **[previsão]** escrito antes de medir.

## 1. Resumo
**O que preocupa**
- **Minha primeira versão dos testes era fraca.** Pegava os erros como a D-46 os descreve, mas o revisor achou 25 formas vizinhas que passavam; 10 mudavam imagem. Corrigi uma vez, e replantei 22 delas: todas pegas (seção 5). As outras variantes de um mesmo erro, que ninguém plantou, podem existir.
- **Dois testes antigos dependem de um defeito do cone** e vão falhar quando o passo 5 o consertar (seção 6). Não mudei a conferência de nenhum; está no "Para acompanhar".
- **Um caso vai além dos sete tipos:** vidros que se cruzam, no teste do R7. Entrou porque o erro muda o `cap12` (seção 4).
- **Os testes novos só rodaram no Windows.** O Linux, no CI, depois do push.

**O que está bom:** 252 testes passam, sem avisos; 40 erros plantados, 40 pegos; portão com 12 `identica`; nenhum valor esperado errado na conferência do revisor.

## 2. Ponto de partida

| O quê | Esperado | Achado |
|---|---|---|
| Ramo e commit | `enki`, `781ed01` | iguais, também no remoto |
| Árvore | limpa | limpa |
| CI de `781ed01` | verde em Linux e Windows | verde nos 6 jobs, [run](https://github.com/ViniciusSJV/renderer/actions/runs/53200620153), por `ci-green.js` |

Tudo [verificado].

## 3. O que mudou

| Arquivo | O que mudou |
|---|---|
| `tests/speed_guard.rs` | sete testes no fim; a linha de `use`; um comentário num teste antigo (`:507`) |
| `CLAUDE.md` | a contagem: 252 |
| `docs/plan/` | spec: casos 27 a 33, 252 e 254; estado: a linha da parada e o "Para acompanhar"; passagem: o Linux |
| [stop-5.md](stop-5.md) | o CI da P5b passou em Linux e Windows; o tempo no Linux continua sem medida |

| Erro | Teste | De onde sai o esperado |
|---|---|---|
| A1 | `:580`, `caps_are_hit_by_a_rising_ray_too` | reta contra a lateral e os planos y = -1 e y = 1; para x e para z, em duas velocidades |
| A2 | `:605`, `a_ray_parallel_to_the_cone_side_still_reaches_the_cap` | o raio nasce sobre a lateral (t = 0) e passa pelo centro da tampa (t = ±0,5) |
| A3 | `:620`, `a_triangle_is_hit_from_both_faces` | plano z = 0 visto de z = 5 e de z = -5 |
| A4 | `:638`, `the_cone_rim_belongs_to_the_cap_and_not_to_the_side` | a lateral não inclui o limite, como no livro; x = 1 toca a borda das duas tampas |
| R7 | `:657`, `two_glasses_at_the_same_t_keep_their_own_indexes` | bolas encostadas, uma dentro da outra e cruzadas; índices lidos do desenho |
| R8 | `:705`, `on_a_tie_the_child_comes_before_the_subgroup` | a regra da D-27: filhos antes dos subgrupos |
| R9 | `:718`, `a_group_uses_its_children_and_its_subgroups` | paredes em z = 3 e z = 5, olho em z = 1, grupo deslocado |

## 4. Previsão e resultado
Previsão escrita às 22:12, antes de mudar os testes: [forecast-d46.json](forecast-d46.json), sha256 `c6e82cee7392...`.

- **Testes:** `cargo test --locked`: 252 passam, 0 falham. Da régua: 22 passam. [verificado]
- **Portão:** `node tools/enki/gate-run.js`, sem previsão: saída 0, APROVADO, 12 `identica`. Na primeira vez ele reaproveitou a medida da P5b, porque as fontes são as mesmas (`12749ec4adf1...`). Tirei a medida guardada e rodei de novo: medida nova, mesmo resultado. [verificado]
- **A previsão errou:** dizia que os 245 antigos deixavam passar tudo, e que só falharia o teste do tipo. Em 4 das formas plantadas, testes antigos também pegam; em algumas, falha mais de um teste novo.

## 5. Erros plantados
Cada erro numa cópia própria, com a sua pasta `target`. Em cada uma: 252 passam sem o erro; depois, com ele. O roteiro exigiu a linha `Compiling renderer` nas duas vezes. [verificado]

**Os sete tipos**, com a mensagem do teste daquele tipo:

| Erro | Falham antigos | Mensagem |
|---|---:|---|
| A1, cilindro: tampas só com o raio descendo | 0 | `cilindro, subindo pelo eixo...: left: [], right: [2.0, 4.0]` |
| A1, cone: o mesmo | 0 | `cone, subindo pelo eixo...: left: [3.0, 3.0], right: [3.0, 3.0, 2.0, 4.0]` |
| A2, tampas perdidas no raio paralelo, em `each_t` | 0 | `tampa de baixo, b > 0: left: [-0.0], right: [0.0, -0.5]` |
| A2, o mesmo, dentro da conta da lateral | 1 | a mesma |
| A2, raio paralelo calado com `b > 0` | 0 | `tampa de baixo, b > 0: left: [-0.5], right: [0.0, -0.5]` |
| A2, calado com `b < 0` | 3 | `tampa de baixo, b < 0: left: [0.5], right: [0.0, 0.5]` |
| A3, só responde olhando para +z | 0 | `triangulo comum em 0.25, 0.25, olhando para z -1: left: [], right: [5.0]` |
| A3, só olhando para -z | 9 | `... olhando para z 1: left: [], right: [5.0]` |
| A4, `<=` no mínimo, no 1º e no 2º `t` (2 erros) | 0 | `lateral em y = -1, no limite: left: [4.0]` e `[6.0]`, `right: []` |
| A4, `<=` no máximo, no 1º `t` | 0 | `lateral em y = 1, no limite: left: [4.0], right: []` |
| A4, `<=` no máximo, no 2º `t` | 1 | `lateral em y = 1, no limite: left: [6.0], right: []` |
| A4, tampa sem a borda | 0 | `borda das duas tampas, descendo: left: [], right: [4.0, 2.0]` |
| R7, só o `t` | 0 | `encostadas, acerto 2, por Hit: left: (1.5, 1.0), right: (1.0, 2.0)` |
| R7, `t` e material | 0 | `encostadas, acerto 2, por Hit: left: (1.5, 1.0), right: (1.0, 1.5)` |
| R8, subgrupos antes dos filhos | 0 | `filho vermelho, subgrupo na mesma distancia: cor` azul |
| R9, filhos ignorados se há subgrupos | 0 | `filho em 3, subgrupo em 5: cor` azul, e devia ser vermelha |

**Depois da correção, mais 23, todas pegas,** nenhuma por teste antigo: 22 das 25 que tinham passado, e a R9 no caminho antigo, que já era pega.

| Tipo | Formas |
|---|---|
| A1 | tampas perdidas só com o raio inclinado em z (cilindro e cone); só com o raio lento (cilindro) |
| A2 | sinal trocado com `b > 0`; calado, menos em t = 0; só `t` positivo |
| A3 | aresta perdida pela outra face; só o triângulo suave |
| A4 | tampa com folga de EPSILON e de 0,05; borda perdida subindo; limite da lateral apertado em EPSILON |
| R7 | comparar o transform; transform e material; só o `t`, no caminho antigo; quem está dentro achado pelo transform |
| R8 | no caminho antigo; só quando há vários subgrupos |
| R9 | filhos com o raio do mundo; só o primeiro filho; só o primeiro subgrupo; no caminho antigo |
| Fora dos sete | tirar o último vidro da conta, e não o que o raio deixou (`src/intersection.rs:133`) |

**Não replantei três das 25:** limite da lateral apertado em 0,05, que é a forma maior da de EPSILON; e filhos, ou subgrupos, percorridos ao contrário, que não são dos sete tipos nem mudam imagem.

**Tropeço meu:** na primeira rodada, as cópias dividiam a pasta `target`, e o cargo reaproveitou o programa da cópia anterior, com o erro dela. O roteiro parou sozinho, pela falta da linha `Compiling renderer`. Apaguei as cópias e recomecei.

## 6. Achados, não corrigidos
Todos em "Para acompanhar", no [estado](../../plan/status.md).
- **Dois testes antigos dependem do defeito do raio paralelo ao cone.** Com o cone consertado em cópia, falham `each_shape_gives_every_t_in_the_expected_order`, que conta 1 acerto onde o certo são 2, e o do livro, em `src/cone.rs:193`, que espera `t` 0,35355. Os sete novos passam. [verificado]
- **`Hit` montado à mão:** se o passo 5 puser um campo novo em `Hit`, o arquivo de testes não compila até ser ajustado. [verificado pelo revisor]
- **Empate no caminho antigo:** o teste do R8 também olha `Groups::intersect`, cuja ordenação não promete a ordem no empate. Funciona no Rust 1.98.1, que é fixo; outra versão poderia reprovar código certo. [leitura, do revisor]

## 7. Revisão separada
Outro agente, em cópias, em duas vezes: a primeira versão e a correção. O que segue foi executado por ele.

**Primeira leitura**

| O que achou | O que fiz |
|---|---|
| 25 formas erradas que passavam; 15 não apareciam nem nas 12 cenas | reforcei os sete testes (seção 5) |
| O teste do R7 reprovava código certo: achar o vidro por endereço. A lista guardava uma cópia do objeto em cada linha | os acertos da mesma bola apontam para o mesmo objeto; a troca agora passa |
| Fora dos sete tipos: `containers.pop()` passa pelos testes e muda 4949 pixels do `cap12` | entrou o caso das bolas cruzadas, pela sua exceção |
| Fora dos sete tipos, sem mudar imagem: percorrer filhos ou subgrupos ao contrário | só anotado aqui |
| "A meia unidade da lateral" estava errado: meia unidade é o `t` | corrigido |
| Mensagens fracas em R8 e R9 | agora dizem o caso |
| A regra da previsão não se cumpriu | seção 4 |

**Releitura da correção,** antes deste relatório: nenhum teste errado, nada a mudar. Ele refez os valores novos à mão e rodou 10 mudanças certas: P6 e P7 do protótipo, caixas certas, esfera com raio certo, cone consertado, busca por endereço, raízes por outra conta, `--release`. Os sete novos passam em todas.

**Não procede, conferido por ele**
- valor esperado tirado do código: não, todos saem da geometria;
- a parede preta do grupo misto se confundir com "não acertou nada": não, o esperado é vermelho ou azul;
- a caixa somada à mão atrapalhar a P6: não;
- primeira versão dele das raízes reprovando 4 testes: o erro era dele.

**Não conferiu:** os testes novos no Linux, o portão, o tempo de render, as mudanças em `docs/` e no `CLAUDE.md`.

## 8. O que você valida

| Abra | O que deve aparecer | O que significa se bater |
|---|---|---|
| `git status` | `CLAUDE.md`, `tests/speed_guard.rs` e `docs/` | `src/`, `caps/` e a régua não mudaram |
| `tests/speed_guard.rs:605-616` | `t` 0 e ±0,5; longe da lateral, só contagem e sinal | o `t` errado de hoje não foi gravado |
| `tests/speed_guard.rs:507` | o aviso sobre a contagem 1 | o defeito está escrito no teste antigo |
| `tests/speed_guard.rs:687` | as bolas cruzadas | o caso além dos sete tipos |

**Executado por mim:** CI (consulta), testes, 43 cópias (40 erros e 3 trocas certas), portão. **Só pelo revisor:** o que a seção 7 diz. **Só lido:** o que está marcado [leitura]. **Ninguém conferiu:** os testes novos no Linux; o tempo no Linux.

## 9. Tempo gasto
Das 22:10 às 22:41, cerca de 31 minutos: 15 do revisor, nas duas leituras, a segunda em paralelo com os erros replantados.

## 10. Commit proposto
Arquivos: `tests/speed_guard.rs`, `CLAUDE.md` e `docs/`.
```
Passo 3: testes das tampas, do triangulo pelas duas faces, do vidro no mesmo t e do grupo misto (D-46)
```
Validado pela pessoa em 2027-01-01, que pediu também o push. O estado e a passagem para a P6 entram no mesmo commit.
