# Passo 3, Parada 11: P9, o fechamento

**Data:** 2027-01-02. **Estado:** linha de base gravada com o "pode gravar" de 2027-01-02. Validada de antemão pela pessoa na mesma data, com condições (seção 15). O CI do commit da P9, `02a3d0b`: [CI verde](https://github.com/ViniciusSJV/renderer/actions/runs/53247311553) nos 6 jobs, em Linux e Windows (anotado em 2027-01-02, na spec do passo 4). **O passo 3 está fechado.**
**Escopo:** só a P9, na [spec](../../plan/spec-03-speed.md). Nenhuma linha de `src/`, de `tests/` ou de `tools/ruler/` mudou; em `tools/`, só as duas linhas da linha de base. O passo 4 não começou.

Legenda: **[verificado]** li ou executei nesta sessão; **[leitura]** interpretação minha; **[relatório]** veio de um relatório do passo, sem refazer agora; **[previsão]** escrito antes de medir.

**As seções 1 a 13 são da 3a, antes da gravação;** 14 e 15, da gravação e da 3b.

## 1. Resumo
**O que preocupa**
- **Onze erros, plantados de propósito, ainda passam pelos 262 testes** (seção 9). O código não tem nenhum deles. As comparações que pegam parte deles são programas à parte e não rodam no CI.
- **O ganho da sombra pode não durar.** Ele supõe que todo objeto tapa a luz por inteiro, e o passo 4 pode mudar isso (D-36). O tempo final será medido de novo lá.
- **O job `regua` do Linux ficou 40 s mais lento no CI,** de 58 para 98 s: o limite de cima do que eu previa. É uma rodada só de cada lado.
- **O tempo de render só foi medido nesta máquina, no Windows.** Não há número para o Linux.
- **Na 3a não houve revisor separado.** Ele conferiu na 3b (seção 15).

**O que está bom:** contra `e2309d3`, a `cena_video` ficou 11,2 vezes mais rápida em 1920x1080 e 11,8 em 4K; a `librarian_measure`, 9,0 em 4K. As imagens são as mesmas, e os tempos ficaram a menos de 2% da previsão.

## 2. Ponto de partida

| O quê | Esperado | Achado |
|---|---|---|
| Ramo e commit | `enki`, `12505ff` | iguais, também no remoto, depois do `git fetch` |
| Árvore | limpa | limpa |
| CI de `12505ff` | verde em Linux e Windows | verde nos 6 jobs, [run 53244561748](https://github.com/ViniciusSJV/renderer/actions/runs/53244561748), por `ci-green.js` |
| Ferramentas | Rust 1.98.1 | Rust 1.98.1, Node 24.19.0 |
| Caixa de decisões | vazia | vazia |

Tudo [verificado].

## 3. Conferências
Previsão: [forecast-p9.json](forecast-p9.json), sha256 `2a03b7c0db74...`, escrita antes de rodar. Tudo [verificado].

| Conferência | Resultado |
|---|---|
| `cargo test --locked` | 262 passam, 0 falham, 0 ignorados, sem avisos |
| `cargo test --release --locked`, em cópia, com a compilação da P8 | 262 passam, 0 falham |
| `node --test tools/ruler/measure.test.js` | 22 passam |
| `node tools/enki/gate-run.js --again`, sem previsão | saída 0, APROVADO, 12 `identica`, medida nova; fontes `796119f96d81...`, as da P8 |
| `node tools/ruler/history.js` | 179 commits, 0 misturados |

**Contagem final, malha 64x64,** duas execuções em cada commit. A imagem é a mesma nos dois, `640dc34ef3e5...`.

| | `e2309d3` | Final | Tabela da spec |
|---|---:|---:|---:|
| Inversas | 527966 | 25276 | 25276 |
| Grupos: `collect` 190190 + `any` 46503 | 321274 | 236693 | 236693 |
| Caixas | 321274 | 236693 | 236693 |
| Objetos em grupo | 186522 | 127230 | 127230 |
| Triângulos | 186522 | 127230 | 127230 |
| `is_shadowed` | 5694 | 5187 | 5187 |
| `shade_hit` | 5694 | 5694 | 5694 |
| `color_at` | 5853 | 5853 | 5853 |

As contagens em 4K que a spec cita vêm do protótipo e não foram refeitas.

## 4. Tempo de render
Ryzen 9 9900X, 24 threads, Windows 11, Rust 1.98.1. Um bloco só, das 01:00:54 às 01:05:14, com a gravação pausada e uma medida por vez. Rodízio `ABC BCA CAB ACB CBA`, conferido pelo roteiro antes de medir; uma medida jogada fora por cena. `render_ms`, em ms; entre parênteses, a posição. [verificado]

| Cena | Versão | Rodadas 1 a 5 (posição) | Mediana | Total: mediana |
|---|---|---|---:|---:|
| `cena_video` 1920x1080 | `e2309d3` | 7453(1) 7455(3) 7454(2) 7462(1) 7482(3) | 7455 | 7663 |
| | P7 | 773(2) 771(1) 771(3) 774(3) 768(2) | 771 | 979 |
| | P8 | 668(3) 663(2) 663(1) 661(2) 663(1) | **663** | 852 |
| `cena_video` 3840x2160 | `e2309d3` | 29921(1) 29707(3) 29958(2) 30023(1) 29927(3) | 29927 | 30229 |
| | P7 | 2983(2) 2978(1) 2981(3) 2964(3) 2966(2) | 2978 | 3281 |
| | P8 | 2539(3) 2542(2) 2544(1) 2545(2) 2554(1) | **2544** | 2821 |
| `librarian_measure` 3840x2160 | `e2309d3` | 4197(1) 4190(3) 4068(2) 3982(1) 4157(3) | 4157 | 4272 |
| | P7 | 564(2) 543(1) 545(3) 543(3) 543(2) | 543 | 658 |
| | P8 | 464(3) 462(2) 472(1) 463(2) 467(1) | **464** | 578 |

**Contra a previsão da spec**

| Cena | `e2309d3`: previsto, medido | Até a P7: previsto, medido | Com a P8: previsto, medido | Vezes: previsto, medido |
|---|---:|---:|---:|---:|
| `cena_video` 1920x1080 | 7324, 7455 (+1,8%) | 763, 771 (+1,1%) | 652, 663 (+1,7%) | 11, 11,2 |
| `cena_video` 3840x2160 | 29386, 29927 (+1,8%) | 2942, 2978 (+1,2%) | 2508, 2544 (+1,4%) | 12, 11,8 |
| `librarian_measure` 3840x2160 | 4201, 4157 (-1,1%) | 540, 543 (+0,6%) | 467, 464 (-0,7%) | 9, 9,0 |

**Quanto é do código e quanto é do compilador**

As porcentagens são a mediana das diferenças rodada a rodada, e não a divisão das medianas; as vezes dividem as medianas, antes de arredondar.

| Cena | Só o código, até a P7 | O compilador, P8 contra P7: mediana (extremos) | As duas |
|---|---:|---:|---:|
| `cena_video` 1920x1080 | 9,7 vezes | -13,9% (-14,6 a -13,7) | 11,2 vezes |
| `cena_video` 3840x2160 | 10,1 vezes | -14,6% (-14,9 a -13,9) | 11,8 vezes |
| `librarian_measure` 3840x2160 | 7,7 vezes | -14,8% (-17,8 a -13,4) | 9,0 vezes |

- **PNG iguais entre as três versões,** nas 5 rodadas e na medida jogada fora, comparados pelo sha256 do arquivo: `f51ba0bf9663...`, `8dd478a6b6ce...` e `09598761f47c...`.
- **Limites:** com 5 rodadas, as posições não ficam equilibradas. Em primeiro, segundo e terceiro lugar, `e2309d3` roda 2, 1 e 2 vezes; a P7, 1, 2 e 2; a P8, 2, 2 e 1. Não houve controle neste bloco: a spec não o pede no fechamento. As diferenças são muito maiores que a variação entre rodadas.

## 5. Tempo dos jobs do CI
Lido na API do GitHub [verificado]. Antes, `a6856c0` ([run 53238884856](https://github.com/ViniciusSJV/renderer/actions/runs/53238884856)); depois, `12505ff`.

| Job | Antes | Depois | Diferença |
|---|---:|---:|---:|
| `regua`, Linux | 58 s | 98 s | **+40 s** |
| só o portão, dentro dele | 40 s | 84 s | **+44 s** |
| `regua`, Windows | 75 s | 86 s | +11 s |
| só o portão, dentro dele | 48 s | 65 s | +17 s |
| `testes`, Linux | 27 s | 27 s | 0 |
| `testes`, Windows | 69 s | 65 s | -4 s |
| `sistemas` | 8 s | 10 s | +2 s |
| `historico` | 15 s | 13 s | -2 s |

- **A previsão era de 20 a 40 s a mais em cada `regua`.** O Linux ficou no limite de cima, e o Windows, abaixo da faixa.
- **Entre os dois commits entraram a P7, a P8 e o teste da D-51.** A compilação da P8 explica quase tudo [leitura].
- É uma rodada de cada lado, em máquinas que o GitHub sorteia. O limite do job é de 30 minutos.

## 6. Linha de base: o que muda no arquivo
Gerei a candidata num clone fora do repositório, com medida nova. O portão aprovou. [verificado]

| Campo de `tools/ruler-baseline.json` | Hoje | Depois |
|---|---|---|
| `meta.aprovado_por` | `ViniciusSJV, 2026-12-31` | o seu nome e a data |
| `meta.fontes` | `2ad254a5f907...` | `796119f96d81...` |
| `meta.regua` | `15fa2909b258...` | igual |
| `meta.erros_conhecidos` | vazio | igual |
| `itens` | 12 `identica` | iguais |

**São duas linhas.** As referências, em `tools/ruler/refs/`, não mudam. Na 3a, o arquivo do projeto ficou como estava; a gravação está na seção 14.

## 7. O que ficou diferente da previsão
- **Testes, portão, contagem, congelados e linha de base:** nada.
- **Tempo:** os nove números ficaram entre -1,1% e +1,8% do previsto.
- **CI:** o Windows perdeu menos que o previsto (seção 5).
- **Ao longo do passo** [relatório]: a P5a piorou a `librarian_measure` em cerca de 5%, fora do limite de 3%, com exceção sua (D-45). Ganharam menos que o previsto, sem furar piso, contando só diferenças de mais de 1 ponto: a P2 (-46,0%, previsto -48%), a P3 (-16,4%, previsto -19%) e a P5b (-49,3%, previsto -53%) na `librarian_measure`; e a P7 na `cena_video` (-4,4%, previsto -6%).

## 8. Critério de pronto

| Critério da spec | Situação | Onde |
|---|---|---|
| 262 testes e 22 da régua | cumprido [verificado] | seção 3 |
| Portão com saída 0 e 12 `identica`, em cada parada | cumprido: agora [verificado]; nas anteriores [relatório] | seção 3; relatórios 1 a 10 |
| `git diff --stat e2309d3` vazio nos congelados, `caps/`, `README.md`, `Cargo.lock`, `.obj` e `tools/ruler/` | cumprido [verificado]; `tools/` e `.github/` inteiros também | rodado da raiz |
| Cada parada de P2 a P8 acima do piso; a P5a até 3% pior, com a exceção da D-45 | cumprido, com essa exceção [relatório] | relatórios 2 a 5, 7 e 9 |
| Contagem da malha igual à tabela | cumprido [verificado] | seção 3 |
| Tempo com e sem a compilação | cumprido [verificado] | seção 4 |
| `history.js`: 0 misturados | cumprido [verificado] | seção 3 |
| CI verde em todos os jobs, em Linux e Windows | cumprido em `12505ff` e no commit da P9, `02a3d0b` [verificado] | seção 2 e início |

**Passo fechado:** o CI do commit da P9 ficou verde.

## 9. Balanço do passo 3
O que segue vem dos relatórios 1 a 10, menos onde está marcado.

### O que a spec não previu
- **Três mudanças de comportamento a mais.** A spec nasceu com uma exceção, a do NaN na sombra. Entraram o NaN ou infinito no raio (D-42), o transform sem inversa (D-48) e o sinal do NaN na inversa (D-53). Nenhuma muda imagem.
- **O limite da malha mudada era mais largo** do que ela dizia (D-47).
- **Um caso novo na P2:** imagem de tamanho absurdo terminava calada, com um PNG errado (D-39).
- **A P5a ficou de 22 a 24% mais lenta na primeira versão.** A spec avisava do risco, mas não do tamanho. A reserva da lista resolveu quase tudo (D-44).
- **O portão mais lento com a P8** (D-52).
- **Muito mais testes.** O ensaio previa 9 novos; foram 41, e quatro commits só de teste (D-43, D-46, D-49 e D-51).
- **O meu rodízio tinha falhas:** o controle sempre no meio e, na P5b, a mesma versão duas vezes seguidas. Foi consertado na P6.
- **Uma frase errada na spec:** "outra ordem muda o `cap12`". Três ordens da soma plantadas na P7 não mudaram imagem nenhuma. Trocar a divisão por `1/determinant` muda, sim, 8635 pixels.

### O que o revisor achou e eu não
| Parada | No código, antes do commit | Nos testes, nas ferramentas ou no texto |
|---|---|---|
| P1 | | 29 dos 44 erros que plantou passavam pelos testes |
| P2 | a imagem de tamanho absurdo, calada | propôs o teste da largura 0; a falta dele eu também tinha visto |
| P3, P4 | | a quebra que some também com números finitos; eu dizia que só com entrada inválida |
| P5a | | `each_t` podia calar todo `t` negativo, e os testes passavam |
| P5b | | furos A1 a A4 nos testes; seis pontos cegos no meu comparador |
| D-46 | | 25 formas erradas que passavam; 10 mudavam imagem; um teste reprovava código certo |
| **P6** | **sombra perdida numa malha válida; NaN calado em três situações** | três conferências do teste novo estavam vazias |
| D-49 | | conferir só a primeira ou só a última peça da malha passava |
| P7, P8 | | faltava uma classe de números na comparação; faltava o custo no Librarian |
| D-51 | | limite relativo e infinito passavam; a primeira correção fechou só metade |

**A P6 foi o caso mais sério:** sem o revisor, a minha primeira versão teria perdido sombra numa malha válida, com os testes e o portão aprovando.

### Os alarmes dele que não procediam
Foram poucos. Os dois primeiros não mudaram código; o terceiro procedia em parte, e mudou.
- **P8:** o portão em 34,0 s. Havia outras compilações ao lado; sozinho, deu 26,6 s.
- **D-46:** quatro testes reprovando uma conta que ele escreveu. O erro era da conta dele, e ele mesmo viu.
- **P6, em parte:** nos dois casos de sombra perdida que refez com conta exata, a resposta nova era a certa, e a antiga, a errada. O alarme valia assim mesmo, porque o passo prometeu a resposta de antes: o limite de tamanho da malha caiu de 10 mil para 10.

Na P1, eu achei que um aviso dele não procedia, e **ele estava certo**. As listas de "procurou e não procede" são suspeitas que ele mesmo descartou, e não alarmes. Os relatórios podem não guardar tudo.

### O que continua sem teste
**Plantei de novo, cada um numa cópia do `12505ff`.** A cópia sem erro também deu 262. [verificado]

| Erro que passa pelos 262 testes | O que se sabe do efeito [relatório] |
|---|---|
| ordenação instável | só aparece com mais de 20 acertos e empate; a comparação da P5b pega |
| acerto em `t` = 0 aceito na cor | a comparação da P5b pega |
| filhos do grupo percorridos ao contrário | muda quem ganha no empate; nenhuma imagem mudou |
| "atrás da superfície" medido sem o desvio do ponto | o revisor não achou cor que mude |
| NaN depois de um acerto válido também quebra | nem a caça da sombra pega; nenhum caso conhecido |
| `t > 1e-7` no lugar de `t > 0` na sombra | só anotado |
| sem folga do lado do ponto; folga de 1e-12 (2 erros) | 0 respostas erradas em 48 milhões de raios |
| limite da malha em 100 ou em 1000 (2 erros) | com 1000 há um caso conhecido; com 100, nenhum |
| triângulo com transform que tem inversa aceito na malha | só com a última linha da matriz fora do comum |

**Sem plantar de novo** [relatório]
- No limite da inversa: limite que diminui em objeto pequeno, e inclinação acima de 1e6 recusada (D-51).
- Nas formas: a lista está em "Para acompanhar", no [estado](../../plan/status.md), ligada ao passo 5.
- **A compilação da P8 não passa por `cargo test` no CI.** Lá, só os jobs `regua` e `sistemas` a veem. Aqui os 262 passaram com ela.
- As comparações da P5b, da P6 e da P7 estão guardadas, mas não rodam no CI.

## 10. Para o fechamento: o que as paradas deixaram

| Item | Destino |
|---|---|
| `CLAUDE.md` diz 57 s para o portão (P3 e P8). Agora deu 15,4 s; com as dependências do zero, 24,4 s na P8 | feito na 3b |
| `CLAUDE.md` diz 11 s para a `cena_video` em 960x540 com 4 threads, de antes do passo | medido de novo na 3b (seção 15) |
| Frase "outra ordem muda o `cap12`", na spec | feito na 3b |
| Citações de linha do `status.md` (P8) | feito no commit da P8 |
| Tempos de `e2309d3` na tabela do estado | feito na 3b |

## 11. O que você confere

| Abra | O que deve aparecer | O que significa se bater |
|---|---|---|
| `git show --stat` do commit da P9 | `CLAUDE.md`, `docs/` e `tools/ruler-baseline.json` | código, testes e referências não mudaram |
| `tools/ruler-baseline.json:3` e `:5` | `2027-01-02` e fontes `796119f9...` | a linha de base é a do código da P8 |
| `docs/plan/status.md`, "Onze erros" | oito no passo 4, três no passo 5 | a D-54 está como você pediu |
| os dois runs da seção 5 | 58 e 98 s, 75 e 86 s | os tempos do CI são esses |

## 12. Executado, lido e não feito
- **Executado nesta sessão:** seções 2 a 6; o `git diff` e o `history.js` da seção 8; os 11 erros da seção 9.
- **Só lido, nos relatórios:** o ganho e o portão das paradas anteriores, e o resto do balanço.
- **Não feito:** tempo no Linux; contagens em 4K; as comparações da P5b, da P6 e da P7.

**Tropeços meus**
- A primeira conferência dos congelados rodou na pasta errada, e o "vazio" dela não valia. Refiz da raiz.
- O roteiro dos erros plantados falhou na primeira vez, antes de testar qualquer coisa.
- Plantei um 12º erro, no cubo, no lugar errado: ali ele não muda nada. Não conta nos onze.

## 13. Tempo gasto
Do primeiro horário anotado, 00:57, até 01:09: cerca de 12 minutos. A leitura inicial, antes disso, não foi cronometrada. A medida levou 4 min 20 s.

## 14. A gravação
Tudo [verificado].
- `gate-run.js --record --approved-by "ViniciusSJV, 2027-01-02"`: saída 0, APROVADO. **Reaproveitou a medida da 3a,** sem medir de novo. Linha de base nova: sha256 `565750a47f7c...`.
- **Mudaram só as duas linhas previstas** na seção 6.
- `gate-run.js --again`, sem previsão, contra a linha de base nova: saída 0, APROVADO, 12 `identica`, medida nova, 14,1 s.

## 15. A 3b
**Cena do vídeo em 960x540 com 4 threads** [verificado]: sete rodadas, de 648 a 659 ms de render; mediana 650 ms, e 841 ms no total. A variação é de 1,7%: não precisou de pausa na gravação. O número antigo, 11 s, é da base do projeto, com a câmera antiga. Com 24 threads, a imagem é a mesma.

**Documentos:** `CLAUDE.md`, estado, plano, spec, decisões e passagem. Os onze erros foram para "Para acompanhar" (D-54): oito, da sombra, no passo 4; três, no passo 5. O limite da malha e o transform com inversa estavam no passo 5 pela D-50; são da sombra, e mudaram de passo.

**Conferência final** [verificado]: 262 testes e 22 da régua passam; `git diff` vazio em `src/`, `tests/`, `caps/`, `tools/ruler/`, `Cargo.toml` e `Cargo.lock`. O portão da seção 14 é do mesmo código.

**Revisor separado:** outro agente conferiu este relatório e os documentos contra os registros, os relatórios anteriores, o código e a API do GitHub. Refez os onze erros plantados: os onze passam. Nenhum erro em tempo bruto, mediana, contagem, hash ou tempo de job.

| O que achou | O que fiz |
|---|---|
| "Nenhum alarme levou a mudar código": o da P6 levou | corrigido, seção 9 |
| A falta do teste da largura 0 não foi achada só por ele | corrigido, seção 9 |
| A spec ainda dizia que a D-50 está no passo 5 | corrigido; também nas decisões |
| A lista de ganhos menores que o previsto não dizia o corte | corrigido, seção 7 |
| Porcentagens feitas sobre números já arredondados, erradas em um décimo | corrigidas com os números brutos, seções 4 e 7 |
| Variação da cena em 960x540: 1,7%, e não 1,6%; eu dividi pelo maior valor | corrigido, acima |
| Faltava dizer que a P8 contra a P7 é a mediana rodada a rodada | nota na seção 4 |
| 25 s no `CLAUDE.md`, e 24,4 s no resto | corrigido: 24,4 s |
| O plano não citava, no passo 5, a D-47 e a D-54 | incluídas, com a D-40 e a D-51 |

**Releitura:** ele conferiu as correções e achou mais um décimo errado, 10,0 no lugar de 10,1 vezes, na seção 4, além de acertos de texto. Corrigi, e ele leu também essas últimas trocas antes do commit.

**Mensagem do commit,** a da spec:
```
Passo 3, P9: fechamento, com o tempo do codigo e o do compilador
```
**Pastas temporárias:** cerca de 7 GB, fora do repositório, com cópias do código e os registros das medidas. Não apaguei.
