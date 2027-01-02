# Documentação do passo 4, parada 2: a spec

**Data:** 2027-01-02. **Estado:** validada em 2027-01-02, com a D-62 a D-66 e dois ajustes (seção 8). As seções 1 a 7 são de antes deles.
**Escopo:** a [spec](../../plan/spec-04-glass-shadow.md), as decisões D-55 a D-61 e o diagnóstico do bico. Nada mudou em `src/`, `tests/` ou nas referências. Sem commit nem push.

Legenda: **[verificado]** li ou executei nesta sessão; **[leitura]** interpretação minha; **[previsão]** medido só em cópia.

## 1. O que preocupa
1. **A `librarian_measure` deve ficar mais lenta que hoje,** de 2% a 6%, e a `cena_video`, de 1% a 2%. São olhadas rápidas, sem pausa na gravação, e não uma medida. A parada 1 dizia que nenhuma opção ficava mais lenta: valia para o protótipo, e não para o código limpo. Tentei três ajustes, sem efeito, e não achei a causa.
2. **A regra da R2 do protótipo tinha um erro que nem eu nem o revisor vimos:** com dois vidros de índices diferentes cruzados, 302 de 900 raios saíam errados. Está corrigido no ensaio. Nenhuma cena muda com isso.
3. **O corte no bico do bule fica.** É buraco da malha (seção 2).
4. **Coisas que hoje passam vão quebrar com mensagem:** NaN depois de um vidro, vidro com número inválido, visto ou na sombra, e malha de vidro no caminho antigo. Nenhuma cena do repositório chega lá.
5. **O Linux não foi testado.**

## 2. O bico do bule: é buraco, e não a emenda [verificado, em cópia]
O bico é uma peça separada, aberta embaixo, e essa boca fica dentro do corpo. Segui 8 raios: 7 do corte e 1 ao lado, para comparar.

| Pixel | Hoje, com a base aberta | Com a base do bico tampada |
|---|---|---|
| (645, 590) | entra no corpo, entra no bico, **sai do corpo ainda "dentro do bico": 1,5 para 1,5, não dobra** | entra no corpo, entra no bico, sai do bico, sai do corpo: 1,5 para 1,0 |
| (645, 620) | igual | igual |
| (665, 630) e (680, 630) | entra no bico, entra no corpo, **sai do corpo sem dobrar** | entra no bico, entra no corpo, sai do bico, e a saída do corpo vira reflexo por dentro |
| (660, 600), (690, 625) e (700, 620) | igual aos dois de cima | não seguidos |
| (625, 600), ao lado do corte | entra e sai do corpo: 1,5 para 1,0 | igual |

- **A prova:** tampando só a base do bico, o corte azul e vermelho some. Mudam 8.773 pixels da `cena_video` em 1920x1080.
- **Imagem:** `bico-do-bule-base-aberta-base-tampada-tudo-tampado.png`, na pasta das prévias.
- **Destino:** limite escrito na spec, como combinado. O `teapot.obj` é dado original e não muda.

## 3. O ensaio da spec [verificado, em cópia]
Escrevi a versão limpa em duas etapas, com os consertos baratos.

| Conferência | R2 | R2 e R3 |
|---|---|---|
| Testes | 269 passam | 280 passam |
| Hashes das 12 cenas contra o protótipo aprovado | iguais | iguais |
| Com 1, 2 e 24 threads | | as 5 cenas com vidro, iguais |
| Erros plantados | 13, todos pegos | 38, todos pegos |

## 4. Decisões novas, propostas
A tabela está na spec, "Decisões que cumpre": D-62, aviso de faces ao contrário; D-63, vidro com número inválido quebra; D-64, um `count!()` muda de lugar; D-65, o caminho antigo recusa malha de vidro; D-66, a piora que faz parar.

## 5. CI da P9
Anotado no estado, no [relatório da P9](../step-03/stop-11.md), na spec do passo 3 e no `CLAUDE.md`: verde nos 6 jobs. O passo 3 está fechado.

## 6. Revisão separada
**Primeira leitura:** nove pontos, e todos procediam. Nenhum conserto mudou hash.

| O que achou | O que fiz |
|---|---|
| Vidro com número inválido, visto direto, ainda dava NaN ou cor absurda, calada | a D-63 vale também para o objeto que se vê |
| O aviso das faces não tinha teste: cinco erros passavam | caso 18, e os cinco entraram nos plantados |
| O aviso acusava uma garrafa oca certa | peça dentro da caixa de outra não conta; o texto diz "pode" |
| Duas formas iguais em dois subgrupos contavam como uma, já hoje | corrigido, caso 3 |
| A conferência das faces estava na P2, e é condição da R2 | passou para a P1 |
| Desenho em grupo e vidro sem tampa não tinham teste | casos 10 e 12 |
| Dois limites escritos pela metade | completados |
| O espelho mexia também em malha opaca | só no vidro |
| Faltavam o comando da contagem, a coluna da P1 e a conta à parte | incluídos; a conta é o `livro.js` |

**O que ele tentou e não quebrou** [revisor]: a parede de dentro contra o código de hoje, em 45.985 acertos, bit a bit; a borda em grupos aninhados, 300.000 raios; os índices com até 4 malhas cruzadas, 53.923 raios; 800.000 cores sem vidro; a conta do livro, refeita.
**Ele não conferiu** o tempo, o Linux, o portão com a previsão nem o diagnóstico do bico.

**Releitura:** oito dos nove fechados. A D-63 ainda tinha dois furos na sombra: desenho com cor NaN saía como sombra clara, e transparência NaN ou negativa, como sombra preta. Fechei os dois, com teste e dois erros plantados a mais, e repeti tudo: 280 testes, os 38 erros, os 12 hashes da P2 e os diffs. **Ele não releu esse último conserto;** ensaiou um igual numa cópia dele. Fora isso, o parecer dele foi "nada que impeça a validação".

## 7. Mensagem de commit proposta
```
Spec do passo 4: sombra do vidro, com as decisoes D-55 a D-67
```
Arquivos: `docs/` e `CLAUDE.md`.

## 8. Ajustes da validação
1. **Linux antes das referências (D-67):** depois do commit da P2, um ramo temporário no GitHub, só para o CI. O motivo é da pessoa: se o Linux der outro pixel, ela quer saber antes de aprovar as imagens. O `ci.yml` não precisa mudar: ele roda em todo push, e o job `sistemas` roda mesmo com a `regua` vermelha. [verificado]
2. **Na P2,** a primeira tarefa do revisor é reler o último conserto dos números inválidos e tentar passar por ele.
