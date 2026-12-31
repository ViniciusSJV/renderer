# Passo 3, documentação, Parada 2: a spec

**Data:** 2026-12-31. **Estado:** validada em 2026-12-31, com dois ajustes (seção 10). As seções 1 a 9 são de antes deles.
**Escopo:** a [spec](../../plan/spec-03-speed.md) e as decisões D-27 a D-34. Nenhum código deste projeto mudou, sem commit nem push. Não começou: a P1.

Legenda: **[verificado]** li ou executei nesta sessão; **[leitura]** interpretação minha; **[previsão]** escrito antes de medir, ou medido só em cópia.

## 1. Riscos
1. **Dois `count!()` mudam de função, e a D-30 autorizou um.** O da caixa era o previsto. O do triângulo acompanha a conta dele, na P5. A contagem da P5 fica igual à da P4, então nenhum número muda por isso. Validar a spec autoriza os dois.
2. **A conferência das malhas ficou.** A D-34 pedia para tirá-la se não fosse necessária, e é: sem ela, pular caixas distantes calou um vértice NaN 5517 vezes e apagou a sombra de um plano em grupo 1742 vezes, na caça da sombra errada.
3. **Um comportamento muda na P6:** `t` NaN sozinho no caminho da luz hoje passa calado como "sem sombra"; passa a quebrar o programa. É o que a D-34 pede. Nenhuma das 12 cenas chega lá.
4. **A P2, sozinha, deixa a `cena_video` cerca de 1,5% mais lenta.**
5. **O Linux não foi testado.** O maior ponto a vigiar é a compilação, na P8.

## 2. O que mudou

| Arquivo | Conteúdo |
|---|---|
| `docs/plan/spec-03-speed.md` | a spec |
| `docs/plan/decisions/step-03.md`, `decisions.md` | D-27 a D-34 |
| `docs/plan/inbox.md` | vazia; próximo número, D-35 |
| `docs/plan/plan.md`, `status.md`, `handoff.md` | situação atual; cubo e esfera em "Para acompanhar" |
| `docs/reports/documentation-03/` | os dois relatórios, os tempos e o protótipo por parada |
| `CLAUDE.md`, `spec-02-camera.md`, `step-02/stop-3.md` | linhas velhas sobre o CI do passo 2, que a passagem mandava acertar aqui |

## 3. O que conferi
Tudo em cópias. [verificado]

| Conferência | Resultado |
|---|---|
| Os diffs de `prototype/`, aplicados em ordem num clone do `e2309d3` | dão o código medido |
| Esse clone, com as sete mudanças | 230 e 22 testes passam; portão oficial com saída 0 e 12 `identica` |
| Cada etapa, uma por uma | 15 cenas iguais, até os bits da cor |
| Os 7 testes da P1 no código de hoje | passam: 228 no total |
| Os 10 erros plantados no código de hoje, com esses testes | os 10 são pegos |
| Os 13 erros plantados no código novo | os 13 são pegos |
| Caça da sombra errada | 0 diferença em 24 milhões de raios |
| `history.js` no projeto | 165 commits, 0 misturados |

## 4. O que mudou em relação ao esboço

| Esboço (Parada 1) | Spec | Por quê |
|---|---|---|
| 5 testes a escrever | 7 na P1 e 2 na P6 | `t` NaN e plano em grupo (D-34) |
| um `count!()` movido | dois | risco 1 |
| a sombra ignoraria `t` NaN | quebra, se nada válido tapar a luz antes | D-34 |
| ganhos medidos em outra ordem | medidos na ordem final | pedido da pessoa |
| sem piso por parada | piso na tabela da previsão | condição da D-27; os valores são proposta minha |

## 5. Onde tive de adivinhar
- Os pisos do ganho: escolhi um pouco abaixo do previsto.
- Que o Linux dará os mesmos pixels, como deu nos passos 1 e 2.

## 6. Limites
- **Só esta máquina e só Windows.**
- **Revisão separada:** não houve. A releitura foi do próprio autor; o revisor entra nas paradas de código.
- Os erros plantados não foram repetidos com a compilação da P8, só no código até a P7.
- O protótipo não tem os comentários de origem que a D-11 pede; eles entram em cada parada.

## 7. O que você valida

| Abra | O que deve aparecer | O que significa se bater |
|---|---|---|
| `docs/plan/decisions/step-03.md` | D-27 a D-34 | as suas decisões foram registradas como você disse |
| Spec, "Previsão do ganho" | uma linha por parada e o piso | sei quando parar e mostrar |
| Spec, tabela do `t` NaN em "O que não muda" | duas linhas mudam | é o comportamento que você pediu |
| Spec, "Contadores" | dois contadores movidos; P4 e P5 com os mesmos números | contador movido não virou ganho |
| Spec, "Limites que ficam" | cubo, esfera, transform, inversas | nada disso é corrigido no passo 3 |

## 8. Tempo
Cerca de 18 minutos desde a D-34, com a caça da sombra, a prova do protótipo e a escrita; 6 foram de medida com a gravação pausada.

## 9. Commit proposto
Arquivos: os da seção 2.
```
Spec do passo 3: performance, com as decisoes D-27 a D-34
```
Validado pela pessoa. O push espera o seu pedido.

## 10. Ajustes pedidos na validação
**1. A P5 virou P5a e P5b (D-35).** Montei as duas em cópias, em cima da P4. [verificado]

| Conferência | P5a | P5b | Até a P8 |
|---|---|---|---|
| Testes | 228 passam | 228 passam | 230 passam |
| Portão oficial | 12 `identica` | 12 `identica` | 12 `identica` |
| `local_intersect` contra a P4, 8 milhões de raios | igual | igual | igual |
| Contagem da malha 64x64 | a da P4 | a da P4 | a da tabela da spec |

- **O protótipo de antes mudava a ordem da lista** que `local_intersect` devolve no cone e no cilindro fechados. As imagens não mudavam, mas a P5a promete o mesmo resultado; corrigi.
- **Errei na primeira divisão:** as tampas do cone eram testadas em raios em que hoje não são. Os 228 testes passaram; a comparação de `local_intersect` pegou. Ela entrou na spec como conferência da P5a.
- **O tempo da P5a não foi medido,** nem o da P5b com a correção. Os números da previsão são da P5 inteira, antes dela.

**2. A ressalva da sombra (D-36)** está em "Para acompanhar", no estado, ligada ao passo 4, e nos limites da spec.

O commit leva a D-35 e a D-36, embora a mensagem aprovada cite só até a D-34.
