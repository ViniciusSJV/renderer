# Passo 3, Parada 10: o teste do limite da inversa (D-51)

**Data:** 2027-01-02. **Estado:** validada em 2027-01-02, com a opção (a) da seção 8. Antes disso, a parada aconteceu sem commit, por um ponto aberto na releitura.
**Escopo:** só o teste da D-51, sobre a P8 (`425e122`). Nenhuma linha de `src/`. A P9 não começou.

Legenda: **[verificado]** li ou executei nesta sessão; **[leitura]** interpretação minha; **[previsão]** escrito antes de medir.

## 1. Resumo
**O que preocupa**
- **Dois erros no limite ainda passam pelos testes** (seção 5): limite que diminui em objeto pequeno, e inclinação acima de 1e6 recusada. Nenhum muda a imagem das 12 cenas nem da `cena_video`. Pela regra da pessoa, ficam anotados para o passo 5.
- **Foram duas rodadas de correção,** e não uma: a primeira fechou o limite relativo só pela metade.
- **O teste guarda o limite de hoje,** não diz que 0,00001 é o melhor número. Está no comentário.
- **O teste só rodou no Windows** até o push.

**O que está bom:** 262 testes passam; 24 erros são pegos, no lugar certo; nenhum código certo é reprovado; portão com 12 `identica`; `src/` igual.

## 2. O que mudou
Um teste, `the_inverse_limit_is_the_same_in_both_places`, em `tests/speed_guard.rs`. Ele pergunta a `is_invertible` e a `inverse`, com os dois sinais:

| Determinante | Resposta de hoje |
|---|---|
| zero; metade do limite; logo abaixo dele, no último bit | sem inversa; `inverse` quebra com `Its is not invertible` |
| exatamente 0,00001; logo acima, no último bit; 1 | com inversa |
| NaN e infinito | com inversa: não são "perto de zero" |

O número pequeno passa pelos quatro lugares da diagonal, e também com um deslocamento de 1e7 e com um eixo esticado 2²⁰ vezes e outro encolhido o mesmo tanto. Nada disso muda o determinante.

## 3. Previsão e resultado
Previsão: [forecast-d51.json](forecast-d51.json), sha256 `185f166edb91...`, escrita antes de mudar os testes. Acertou tudo; não previu as lacunas da seção 5.
- **Testes:** `cargo test --locked`: 262 passam, 0 falham, sem avisos. Com `--release`, 262; com `librarian-count`, 264, porque ele traz 2 testes próprios. Da régua: 22 passam. [verificado]
- **Portão sem previsão:** saída 0, APROVADO, 12 `identica`, com medida nova; fontes `796119f96d81...`, as da P8. O teste não entra nas fontes. [verificado]

## 4. Erros plantados
Cada um numa cópia nova, com `target` próprio. A cópia limpa passou nos 262 antes, e `Compiling renderer` foi exigido nas duas rodadas. Todos refeitos depois da última correção: são 24. Depois disso, só mudou uma palavra de um comentário. [verificado]

| Erro | Em `inverse`: o teste acusa | Em `is_invertible`: o teste acusa |
|---|---|---|
| só o zero exato | no meio e logo abaixo | o mesmo |
| `<=` no lugar de `<` | só em cima | o mesmo |
| limite dez vezes maior | em cima e logo acima | o mesmo |
| limite relativo ao maior número da matriz, com e sem mínimo de 1 (do revisor) | deslocada e esticada | o mesmo |
| limite relativo à escala, simples e ao cubo, com e sem mínimo de 1 (do revisor) | só esticada | o mesmo |
| matriz com uma linha inteira menor que 0,00001 recusada (do revisor) | só esticada | o mesmo |
| infinito recusado, ou teto de 1e12 (do revisor) | infinito, com os dois sinais | o mesmo |

- A mensagem diz o lugar e o número, como `inverse em cima (deslocada 0) 1e-5`.
- Nenhum teste antigo pega os seis da D-51. As seis formas de limite relativo em `inverse` também derrubam um teste antigo, por acaso.
- **Código certo que passa:** `inverse` chamando `is_invertible`, a mensagem montada de outro jeito, e o limite como intervalo, nos dois lugares.

## 5. Revisão separada
Outro agente, em cópias.

| O que achou | O que fiz |
|---|---|
| Limite relativo ao tamanho da matriz passava. Mudaria a resposta de um objeto de escala 0,03 a 100 de distância | corrigido: deslocamento de 1e7 |
| Determinante infinito ou enorme tratado como sem inversa passava. Mudaria a escala 1e5 | corrigido: infinito, com os dois sinais |
| O teste reprovava código certo, se a mensagem fosse montada como `String` | corrigido |
| O comentário dizia "não tem inversa"; é o programa que a trata assim | corrigido |
| Recusar matriz com uma linha inteira menor que 0,00001 passa | corrigido na segunda rodada |
| Limite relativo à escala passava, depois da primeira correção | corrigido na segunda rodada: a matriz esticada |
| Duas variantes ainda passam, depois da segunda | só anotadas: nenhuma muda imagem |

**Procurou e não procede:** limite em `f32` e `EPSILON` mudado no último dígito são pegos; cinco formas certas de escrever a regra passam.

**Última releitura**
- **Código certo reprovado: nenhum.** Seis formas novas passam em debug e em `--release`; três delas, também com `librarian-count`.
- **Variantes que ainda passam,** nos dois lugares, com 262 testes:
  - limite que diminui em objeto pequeno. É plausível: é o jeito natural de "consertar" a escala 0,02 da D-40;
  - inclinação acima de 1e6 recusada. Só um adversário escreveria.
- **Imagens com elas,** executado por ele: 12 `identica` no portão, e a `cena_video` em 1920x1080 igual à do código sem erro.
- **Pediu um acerto de frase no comentário,** feito como ele escreveu; depois disso, não releu.

## 6. O que você confere

| Abra | O que deve aparecer | O que significa se bater |
|---|---|---|
| `git show --stat` do commit | `tests/speed_guard.rs`, `CLAUDE.md` e `docs/` | `src/` não mudou |
| o comentário do teste | "guarda o limite de hoje, 0,00001" | o teste não finge que o número é o melhor |

## 7. Commit
Arquivos: `tests/speed_guard.rs`, `CLAUDE.md` e `docs/`. Validado de antemão pela pessoa em 2027-01-02, com condições que foram cumpridas.
```
Passo 3: teste do limite perto de zero da inversa, nos dois lugares (D-51)
```

## 8. Decisão (respondida: (a); D-51)
- **O que é:** fechar ou não o limite relativo à escala.
- **Analogia:** o teste confere a balança com um objeto longe, mas não com um objeto esticado.
- **Opções:** (a) mais uma rodada: o teste ganha uma matriz com um eixo muito esticado e outro encolhido, nos dois lugares. Ensaiado pelo revisor em cópia: pega o que falta, e o código certo passa. Faltaria repetir os 14 erros e `librarian-count`, e ele relê. (b) Aceitar como está, corrigir a frase do comentário e registrar os dois erros como limite conhecido.
- **Recomendo (a).**
