# Passo 1, Parada 2: aviso de cor inválida

**Data:** 2026-12-29. **Estado:** validada em 2026-12-29.
**Escopo:** só a P2 da [spec](../../plan/spec-01-gate.md), pela [D-15](../../plan/decisions/step-01.md). Não começaram: P3 e P4.

Legenda: **[verificado]** li ou executei nesta sessão; **[leitura]** interpretação minha; **[previsão]** escrito antes de medir.

## 1. Resumo
Nenhum erro grave. As 12 imagens saem com os mesmos bytes e os mesmos hashes, sem aviso. 215 testes passam: os 212 de antes e 3 novos. O aviso custa de 1 a 4 ms na maior imagem; o tempo do render não mudou. O revisor achou um furo nos meus testes e um defeito pequeno no aviso; os dois estão corrigidos, mas ele não releu a correção.

## 2. Ponto de partida

| O quê | Esperado | Achado |
|---|---|---|
| Commit | o da P1, `52583b5`, no ramo `enki` | igual |
| Árvore | limpa | limpa |
| Remoto | sem commit novo | nada novo depois do `git fetch`; não há ramo `enki` lá |
| Linha de base | não existe | não existe |
| Rust | 1.98.1 | 1.98.1 |

## 3. O que mudou

| Arquivo | O que mudou |
|---|---|
| `src/canvas.rs:85-96` | função nova: conta os pixels com algum canal NaN ou infinito e, se houver, escreve `AVISO cor invalida: N pixels` na saída de erro |
| `src/canvas.rs:99`, `:127` | `to_ppm` e `to_png` chamam a função uma vez cada |
| `tests/invalid_color.rs` | três testes, cada um em PPM e em PNG |

- O aviso sai uma vez **por imagem gerada**: um programa que gere PPM e PNG da mesma tela avisa duas vezes, uma por arquivo. Nenhum programa de hoje faz isso. [leitura]
- Se a saída de erro falhar, o aviso se perde e o render continua. O `eprintln!` comum pararia o programa, o que a D-15 recusou.

## 4. Previsão e resultado
- **Previsão:** nenhuma das 12 imagens muda e nenhuma dá aviso. [forecast-p2.json](forecast-p2.json), sha256 `986566b8...`, escrita às 18:23:43, antes de mudar o código. É igual à da P1, porque nada deve mudar.
- **Resultado:** 12 de 12 hashes na previsão; 0 avisos. [verificado]
- **Portão:** não existe ainda; nasce na P3. O protótipo do medidor não foi usado: refiz a conta fora do repositório. A fórmula que reproduz os 12 hashes é o SHA256 de `LARGURAxALTURA`, um fim de linha e os pixels em RGB.

Depois das correções da seção 8, repeti as 12 cenas uma vez com o código final: 12 de 12 hashes, bytes iguais, 0 avisos. [verificado] A tabela de tempos abaixo é de antes delas; o que mudou no programa só roda quando há cor inválida.

O programa antigo, compilado do `52583b5`, e o novo rodaram 7 vezes cada, intercalados, com todos os threads. Os bytes foram iguais em todas. [verificado]

| Cena | Hash previsto e obtido | Arquivo | Tempo antigo, mediana | Tempo novo, mediana |
|---|---|---|---:|---:|
| `cap4` | `1a0d9527d7c5` | bytes iguais | 235 ms | 232 ms |
| `cap5` | `532139b29cd3` | bytes iguais | 113 ms | 114 ms |
| `cap6` | `b5c787b01ea4` | bytes iguais | 141 ms | 135 ms |
| `cap7` | `b208ed3bdd3f` | bytes iguais | 292 ms | 297 ms |
| `cap9` | `8ec6e585702f` | bytes iguais | 274 ms | 284 ms |
| `cap10` | `67d0cdcb6d89` | bytes iguais | 290 ms | 288 ms |
| `cap11` | `80832ba5d43b` | bytes iguais | 1081 ms | 1076 ms |
| `cap12` | `95577c72ae8a` | bytes iguais | 977 ms | 976 ms |
| `cap13` | `8ce703b4d506` | bytes iguais | 1370 ms | **1461 ms** |
| `cap14` | `7082ae902dcb` | bytes iguais | 254 ms | 260 ms |
| `cap15` | `3c928d7aa128` | bytes iguais | 3951 ms | 3945 ms |
| `cena_video` 480x270 | `d07032c21675` | bytes iguais | 737 ms | 737 ms |

**O `cap13` pareceu 6,6% mais lento, e investiguei.** [verificado]
- Repetição com 15 rodadas e uma cópia do programa antigo como controle: antigo 1398 ms, cópia do antigo 1357 ms, novo 1458 ms. O novo saiu de novo acima: 60 e 101 ms, com 41 ms entre os dois antigos.
- Medi então as duas partes em separado, numa cópia, com 18 rodadas de cada, e repeti com o código final:

| Parte do `cap13` (2048x1800), mediana | Antigo | Novo | Antigo, 2ª vez | Código final |
|---|---:|---:|---:|---:|
| render | 1396,2 ms | 1396,8 ms | 1410,4 ms | 1377,8 ms |
| gerar o PNG, onde o aviso entrou | 48,2 ms | 49,5 ms | 47,5 ms | 51,1 ms |

O aviso custa de 1 a 4 ms, menos de 0,3% da cena. Ele não explica os 60 a 101 ms das primeiras medidas; atribuo o resto à variação da máquina. [leitura] O revisor mediu à parte e também não achou lentidão (seção 8).

## 5. Testes
`cargo test --locked`: saída 0; 215 passam (208 da biblioteca e 7 em `tests/`), 0 falham, 0 ignorados, 0 avisos do compilador. [verificado] Nenhum teste antigo mudou.

| Teste | O que confere |
|---|---|
| `nan_color_warns_once_per_image` | dois canais NaN no mesmo pixel: `1 pixels`, uma linha, mesmos bytes |
| `infinite_color_warns_once_per_image` | um pixel inválido só no vermelho, um só no verde (infinito negativo) e um só no azul: `3 pixels`, uma linha, mesmos bytes |
| `valid_colors_do_not_warn` | cores normais, e finitas fora de 0 a 1: saída de erro vazia |

Cada teste se executa de novo num processo filho e lê a saída de erro real.

**Com a regra desligada ou errada**, em cópias do código final: [verificado]

| Mudança | Falha NaN | Falha infinito | Falha a guarda |
|---|---|---|---|
| sem as chamadas | sim | sim | não |
| sem a chamada no PNG | sim | sim | não |
| sem a chamada no PPM | sim | sim | não |
| aviso duas vezes | sim | sim | não |
| conta só NaN | não | sim | não |
| conta só infinito | sim | não | não |
| ignora o vermelho, o verde ou o azul (três testes) | não | sim | não |
| conta só a primeira linha da imagem | sim | sim | não |
| avisa sempre | sim | sim | **sim** |
| a imagem muda (NaN vira 0) | sim | não | não |

## 6. Achados fora da spec
Nenhum.

## 7. Limites
- Só Windows. Eu medi só com todos os threads; o revisor conferiu os 12 hashes também com 2.
- Nenhum teste protege a escolha de não usar `eprintln!`: trocar passa em todos. O revisor conferiu à mão que, com a saída de erro quebrada, o programa termina normalmente.
- O aviso diz quantos pixels, não onde nem por quê. A conta que gera a cor inválida é do passo 6.
- Cor finita e errada não dá aviso.
- Quem abrir a imagem sem ver a saída de erro não fica sabendo. Na régua, o medidor da P3 lê o aviso.
- `librarian_measure*` também passam a poder avisar, porque usam `to_png`; os arquivos deles não mudaram.

## 8. Revisão separada
Feita por outro agente, que não participou da mudança e trabalhou em cópias próprias. **Não achou cor inválida sem aviso, contagem errada nem imagem mudada. Achou um furo nos testes e um defeito pequeno no aviso.**

**Achados reais**

| Achado | Gravidade | O que fiz |
|---|---|---|
| Os testes passavam com o código ignorando o canal vermelho | média | reproduzi; o teste de infinito agora tem um canal por pixel e falha nesse caso |
| Os testes passavam com o código contando só a primeira linha da imagem | dada como teste a incluir | reproduzi; a imagem dos testes agora tem uma coluna e três linhas, e os testes falham nesse caso |
| Vários programas gravando no mesmo log embaralhavam o aviso | baixa | reproduzi; a linha agora é montada antes e gravada de uma vez. 8 programas num cano só, 32.000 avisos: antes, 6.007 inteiros; depois, 32.000. Conferido à mão, sem teste permanente |
| Nenhum teste protege a escolha de não usar `eprintln!` | não deu | anotado nos limites |
| Diferença do `cap13`: eu escrevi "60 a 90 ms", e chega a 101 | texto | corrigido na seção 4 |

**O que ele tentou e não quebrou**

| Tentativa | Obtido |
|---|---|
| NaN, infinito positivo e negativo em cada canal e nos três: 24 casos | contagem certa, um aviso por imagem, bytes iguais aos do programa antigo |
| 300 telas aleatórias | 600 avisos, 0 errados |
| Render real com luz infinita ou material NaN | avisa; bytes iguais aos do programa antigo |
| Valores finitos extremos; pixel inválido coberto por um válido | nenhum aviso, como deve |
| Saída de erro fechada | termina normalmente, mesma imagem |
| 12 cenas, também com 2 threads | 12 hashes na previsão, bytes iguais, 0 avisos |

- **Alarmes falsos, descartados por ele:** o PNG de tamanho 0x0 quebra, mas já quebrava antes; dois avisos quando a mesma tela gera PPM e PNG; o `cap13` mais lento, que nas medidas dele deu 1432 e 1436 ms no antigo e 1458 e 1417 ms no novo.
- **Corrigido depois dele:** os testes e a gravação do aviso. **Ele não leu a correção**; é pequena, e eu repeti os testes, as mutações, as 12 cenas e o tempo.
- **O que ele não conferiu:** o Linux; os `librarian_measure*` rodando.

## 9. Decisões que dependem de você
Nenhuma além do "validado".

## 10. O que você valida

| Abra | O que deve aparecer | O que significa se bater |
|---|---|---|
| `src/canvas.rs:93-94` | o texto `AVISO cor invalida: {} pixels` e a gravação na saída de erro | o aviso é o da spec, com a contagem |
| `src/canvas.rs:99` e `:127` | uma chamada em `to_ppm` e uma em `to_png` | sai uma vez por imagem |
| `tests/invalid_color.rs:41`, `:53` e `:68` | os testes de NaN, de infinito e de imagem normal, com o texto esperado | são os três que você pediu |
| `git diff` | nenhum `count!()` nem arquivo do Librarian | o congelado ficou intacto |

## 11. Para o fechamento
Com o commit: `status.md` e `handoff.md` (P2 validada, próxima P3, linha "Cor NaN vira 1.0 sem aviso") e a contagem de testes no `CLAUDE.md` (212 para 215).

## 12. Tempo
Cerca de 20 minutos, da leitura até aqui, com 6 e meio da revisão separada.

## 13. Commit proposto
Arquivos: `src/canvas.rs`, `tests/invalid_color.rs`, `docs/reports/step-01/`, `docs/plan/status.md`, `docs/plan/handoff.md`, `CLAUDE.md`.
```
Passo 1, P2: aviso de cor invalida ao gerar PPM e PNG, com a contagem de pixels
```
Espera o seu "validado". O push espera o seu pedido.
