# Passo 2, documentação, Parada 2: a spec

**Data:** 2026-12-30. **Estado:** validada em 2026-12-30.
**Escopo:** a [spec](../../plan/spec-02-camera.md) e as decisões D-19 a D-23. Nenhum código mudou, sem commit nem push. Não começou: a P1.

Legenda: **[verificado]** li ou executei nesta sessão; **[leitura]** interpretação minha; **[previsão]** escrito antes de medir, ou medido só em cópia.

## 1. Riscos
1. **O Linux não foi medido.** Os hashes das imagens e dos testes são do Windows. Dois dos 5760 valores dos testes ficam no limite do arredondamento, como já ficam hoje.
2. **`cap12` e `cap13` têm prova mais fraca:** o hash previsto delas vem da própria correção, numa cópia. O desenho por ângulos confere a posição, não cada pixel.
3. **O hash depende de escrever as duas linhas exatamente como na spec.** Outra ordem de contas pode mudar pixels do `cap12`.

## 2. O que mudou

| Arquivo | Conteúdo |
|---|---|
| `docs/plan/spec-02-camera.md` | a spec |
| `docs/plan/decisions/step-02.md`, `decisions.md` | D-19 a D-23; as quatro primeiras vieram da caixa |
| `docs/plan/inbox.md` | vazia; próximo número, D-24 |
| `docs/plan/plan.md` | link da spec; trava na linha do passo 3 |
| `docs/plan/status.md` | trava do passo 3, Librarian, imagens da raiz, dois achados e a situação atual |
| `docs/plan/handoff.md` | a passagem |
| `docs/reports/documentation-02/` | os dois relatórios, os hashes previstos e o desenho do `cap14` |
| `CLAUDE.md`, `spec-01-gate.md`, `step-01/stop-4.md` | linhas velhas do fechamento do passo 1, que a passagem mandava acertar aqui |

## 3. O que conferi na releitura
Tudo em cópias. [verificado]

| Conferência | Resultado |
|---|---|
| Testes da P1 e da P2 | 217 e 220 passam |
| P1 com a regra desligada | 5 falham: casos 1, 2, 3, 5 e 6 |
| P2 com a regra desligada | 5 falham: casos 1, 5 e 6, e as duas câmeras inclinadas do caso 4 |
| A receita da spec, copiada do texto | os quatro hashes saem iguais aos da tabela |
| Desenho por ângulos em `cap12`, `cap13` e `cena_video` | cai sobre as juntas e as arestas, no olho |
| Imagens e contagem do Librarian em `e38254b` | iguais às de `7c84b7f` |
| Troca das 9 referências, só com o R1 | portão com saída 0 |
| `history.js` no projeto, hoje | 161 commits, 0 misturados |
| Linhas citadas, links e caminhos de máquina | linhas e links conferem; nenhum caminho |

## 4. O que mudou em relação ao esboço

| Esboço (Parada 1) | Spec | Por quê |
|---|---|---|
| teste do ângulo só a 45 graus | também reta, e inclinada e girada; horizontal e vertical | pedido da pessoa; o resto é proposta do agente |
| teste do ponto (0, 1, 0) à parte | junto do teste de profundidade | é a mesma câmera |
| contorno com medida nas quatro câmeras | medida só no `cap14`; as outras três no olho | no xadrez, o olho basta |
| aviso ao Librarian neste passo | só os números, e trava no passo 3 | D-23 |

## 5. Onde tive de adivinhar
- Que a diferença do `cap12` e do `cap13` é arredondamento.
- Que o Linux dará os mesmos pixels, como deu no passo 1.

## 6. Limites
- **Revisão separada:** não houve. O método chama o revisor para mudança de código, depois dos testes. Ele entra na P1, na P2 e na P3. A releitura foi do próprio autor.
- Não ensaiei o `history.js` com os commits deste passo, porque não fiz commit.
- Não ensaiei a troca das referências com o zoom, só com o R1.

## 7. O que você valida

| Abra | O que deve aparecer | O que significa se bater |
|---|---|---|
| `docs/plan/decisions/step-02.md` | D-19 a D-23 | as suas decisões foram registradas como você disse |
| Spec, "Previsão das 12 cenas" | parte 1, parte 2 e total | a previsão está separada como pediu |
| Spec, "De onde vem cada valor" | livro, conta à mão ou ângulos | nenhum valor esperado saiu do código corrigido |
| Spec, "Paradas" | "nenhuma referência é gravada" na P1 e na P2 | a troca é uma só, na P3 |
| `docs/plan/plan.md:17` | a trava na linha do passo 3 | a D-23 virou regra |
| `CLAUDE.md:42-43` | 161 commits e `7c84b7f` verde | as linhas velhas foram acertadas |

## 8. Tempo
Cerca de 4 minutos nesta parada, das 23h35 às 23h39. Com a Parada 1 e as decisões, das 23h18 às 23h39, contando as esperas.

## 9. Commit proposto
Arquivos: os da seção 2.
```
Spec do passo 2: camera, com as decisoes D-19 a D-23
```
Espera o seu "validado". O push espera o seu pedido.
