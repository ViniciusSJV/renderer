# Passo 3, Parada 8: os testes da sombra (D-49)

**Data:** 2027-01-01. **Estado:** validada em 2027-01-01, com a opção (a) da seção 8 (D-50). Antes disso, a parada aconteceu sem commit: um teste sem valor da geometria (seção 1) e pontos em aberto na releitura (seção 6).
**Escopo:** só os testes dos oito erros da D-49, sobre a P6 (`0a73cf5`). Nenhuma linha de `src/`. A P7 não começou.

Legenda: **[verificado]** li ou executei nesta sessão; **[leitura]** interpretação minha; **[previsão]** escrito antes de medir.

## 1. Resumo
**O que não bateu**
- **O limite de 10 não tem teste com valor da geometria.** O teste escrito só cobra que a malha responda igual ao mesmo triângulo solto. Ele pega o erro, mas a resposta que guarda, "sombra", é negada pela conta exata.
- **Não achei caso melhor:** em 2,56 bilhões de raios, o limite de 10 mil mudou 461 respostas. Nas 461, a geometria diz luz livre. O revisor buscou por conta própria, em 576 milhões: 44 mudanças, e as 44 iguais.
- **Por que isso acontece** [leitura]: a caixa quase não erra. Quem erra, com coordenadas de milhares, é o `t` do triângulo. O limite de 10 guarda a resposta da P5b, e com ela a imagem idêntica; não guarda uma sombra certa.

**O que também preocupa**
- **Duas variantes passam pelos testes,** achadas pelo revisor (seção 6): aceitar transform que tem inversa, mas não é a identidade; e limite de 100 ou de 1000.
- **O teste da folga depende do último bit** da conta do triângulo. Se ela for reescrita no passo 5, mesmo certa, ele pode falhar. Está no comentário.
- **Os testes novos só rodaram no Windows.**

**O que está bom:** 261 testes passam; os oito erros são pegos; portão com 12 `identica`; `src/` igual.

## 2. O que mudou

| Erro | Teste, em `tests/speed_guard.rs` | De onde sai o esperado |
|---|---|---|
| `<` por `<=` na luz | `:761`, `a_surface_exactly_at_the_light_makes_no_shadow` | face em y = 4, luz em 4 e um fio (2⁻²⁰) depois; quatro formas, soltas e em grupo |
| `>` por `>=` no ponto | `:771`, `a_surface_exactly_at_the_point_makes_no_shadow` | o mesmo, com o ponto em 4 e um fio antes |
| o último `t` decide | `:781`, `a_light_inside_a_shape_is_blocked_by_its_near_side` | luz no centro de esfera, cubo e cilindro: a entrada tapa, a saída fica depois |
| caixa pulada sem folga | `:796`, `a_mesh_a_hair_before_the_light_keeps_its_shadow` | quatro casos sorteados; a conta exata, em inteiros, confirma a sombra nos quatro |
| NaN contado como "atrás" | `:813`, `a_light_with_a_broken_position_is_not_behind_the_surface` | luz em NaN ou no infinito quebra; com a luz boa, não |
| transform do triângulo, e o do subgrupo (2 erros) | `:831`, `a_mesh_with_a_flattened_part_breaks_even_beyond_the_light` | peça achatada não tem inversa, e quebra (D-48); inteira, não |
| limite de 10 por 10 mil | `:860`, `a_huge_mesh_answers_like_its_loose_triangle` | **não vem da geometria:** malha comparada com o triângulo solto |

## 3. Previsão e resultado
Previsão: [forecast-d49.json](forecast-d49.json), sha256 `7cbde99920d0...`, escrita antes de mudar os testes. A dúvida sobre o limite de 10 já estava nela.
- **Testes:** `cargo test --locked`: 261 passam, 0 falham. Da régua: 22 passam. [verificado]
- **Portão sem previsão:** saída 0, APROVADO, 12 `identica`, com medida nova; fontes `eb68402acfa3...`, as da P6. [verificado]

## 4. Erros plantados
Cada erro numa cópia nova, com `target` próprio. A cópia limpa passou nos 261 antes, e `Compiling renderer` foi exigido nas duas rodadas. Nenhum teste antigo pega qualquer um deles. [verificado]

| Erro | Mensagem da falha |
|---|---|
| luz na superfície | `triangulo: luz na superficie` |
| ponto na superfície | `triangulo: ponto na superficie` |
| último `t`, em grupo e solto | `esfera: solta e em grupo`, respostas diferentes |
| sem folga | `caso 0: sombra perdida` |
| NaN "atrás" | `luz NaN`: não quebrou |
| transform do triângulo | `triangulo sozinho, peca achatada`: não quebrou |
| transform do subgrupo | `subgrupo sozinho, peca achatada`: não quebrou |
| limite de 10 mil | `caso 0: malha e triangulo solto`, respostas diferentes |
| conferir só a primeira ou só a última peça (4 variantes do revisor) | `... no fim` ou `... no comeco, peca achatada`: não quebrou |

## 5. Tropeços meus
- Esperei a mensagem errada para a luz em NaN: quem quebra é a criação do raio. Acertei o teste e pus também a luz no infinito, que chega ao `t`.
- Copiei um dígito errado do raio do revisor, e o limite de 10 mil passou na primeira rodada. Corrigi e pus mais dois raios.
- O roteiro esperava 262 testes, e são 261. Ele recusou a rodada, e repeti em pastas novas.

## 6. Revisão separada
Outro agente, em cópias.

| O que achou | O que fiz |
|---|---|
| Conferir só a primeira ou só a última peça da malha passava | corrigido: a peça vem sozinha, no fim e no começo |
| `is_identity()` trocado por "tem inversa" passa. Só muda a resposta se a última linha da matriz for fora do comum; com transform comum, 0 em cerca de 12 milhões de sorteios | não mudei: o valor esperado viria da P5b, não da geometria. Decisão da pessoa |
| Limite de 100 ou de 1000 passa; 5000 é pego | não mudei: vai com a decisão do limite |
| Folga tirada só do lado do ponto, ou de 1e-12, passa; 0 respostas erradas em 48 milhões de raios | só anotado |
| `t > 1e-7` no lugar de `t > 0` passa: o fio do teste é 9,5e-7 | só anotado |
| O teste da folga reprova duas contas certas do `t`, escritas de outro jeito | comentário no teste |
| O teste do limite só vigia enquanto o triângulo solto disser "sombra" | comentário no teste |

**Releitura da correção:** as quatro trocas caem pelo motivo certo, o código certo passa em debug e em `--release`, e nada novo abriu. **Ficam em aberto, para a pessoa:** o teste do limite de 10, e as duas variantes que passam (transform com inversa; limite de 100 ou de 1000).

## 7. O que você valida

| Abra | O que deve aparecer | O que significa se bater |
|---|---|---|
| `git status` | `CLAUDE.md`, `tests/speed_guard.rs` e `docs/` | `src/` não mudou |
| `tests/speed_guard.rs`, comentário acima de `:860` | que a geometria nega a sombra | o teste não finge guardar o certo |
| `tests/speed_guard.rs:831-855` | a peça sozinha, no fim e no começo | a lacuna do revisor foi fechada |

**Ninguém conferiu:** os testes novos no Linux.

## 8. Decisão (respondida: (a); D-50)
A pessoa registrou o motivo: o teste guarda a resposta de hoje, não a da geometria, e a exigência de valor geométrico não valia para esse caso. As duas variantes viram atenção do revisor na spec do passo 5.

O teste do limite de 10 pode entrar comparando a malha com o triângulo solto?
- **(a) Sim (recomendada).** Ele pega o erro da D-49, e o comentário diz o que ele não prova. As variantes da seção 6 ficam anotadas.
- **(b) Não:** o teste sai, e o limite fica sem teste no CI. Seriam 260 testes, e sete dos oito erros pegos.

## 9. Commit proposto
Arquivos: `tests/speed_guard.rs`, `CLAUDE.md` e `docs/`. Validado pela pessoa em 2027-01-01, que pediu também o push.
```
Passo 3: testes da sombra na luz, no ponto, na folga, no NaN e na conferencia da malha (D-49)
```
