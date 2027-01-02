# Passo 3, Parada 7: P6, a sombra para no primeiro acerto

**Data:** 2027-01-01. **Estado:** validada em 2027-01-01, com a opção (a) nas três decisões (D-47 a D-49).
**Escopo:** só a P6 da [spec](../../plan/spec-03-speed.md). A P7 não começou.

Legenda: **[verificado]** li ou executei nesta sessão; **[leitura]** interpretação minha; **[previsão]** escrito antes de medir.

## 1. Resumo
**O que preocupa**
- **Malha mudada depois de montada pode perder a sombra, ou calar um NaN** (seção 8). É o limite da spec, mas mais largo do que ela diz: vale também para quem mexe num grupo de dentro, na caixa, ou remonta só o de fora. Nenhum programa do repositório faz isso. Decisão 1.
- **Há uma terceira mudança, que a spec não cita:** objeto com transform sem inversa quebrava o programa no raio de sombra; agora não quebra se outro objeto já tapa a luz. Decisão 2.
- **Minha primeira versão tinha furos.** O revisor achou sombra perdida e NaN calado com a malha montada do jeito certo. Corrigi, e ele releu duas vezes (seção 9).
- **Luz e ponto exatamente na malha, a folga e o NaN "atrás" continuam sem teste.** Só a caça os pega, e ela não roda no CI. Decisão 3.
- **O controle do tempo saiu mais lento em 11 de 12 rodadas,** mesmo com o rodízio novo, por 0,4% a 0,6%. Não muda a conclusão aqui, mas a posição não explica tudo (seção 10).
- **O código novo só rodou no Windows.** O Linux, no CI, depois do push.

**O que está bom:** 254 testes; portão com 12 `identica`; contagem igual à da spec; 0 diferença fora da regra em 30,8 milhões de raios; `cena_video` -21,2% e `librarian_measure` -14,4%, acima dos pisos.

## 2. Ponto de partida

| O quê | Esperado | Achado |
|---|---|---|
| Ramo e commit | `enki`, o dos testes da D-46 | `enki`, `1c8b17a`, igual no remoto |
| Árvore | limpa | limpa |
| CI de `1c8b17a` | verde em Linux e Windows | verde nos 6 jobs, run 53231096559, por `ci-green.js` |
| Ferramentas | Rust 1.98.1 | Rust 1.98.1 |

Tudo [verificado].

## 3. O que mudou

| Arquivo | O que mudou |
|---|---|
| `src/bounds.rs` | `range` faz a conta de `intersects` e devolve também a entrada e a saída do raio; o contador foi junto (D-30) |
| `src/intersection.rs` | `Hit::blocks`: se um `t` tapa a luz; quebra com NaN antes de um acerto válido |
| `src/groups.rs` | `any`: para no primeiro acerto e pula caixa pela distância; `trusted_parts`: se a caixa é de confiança |
| `src/world.rs` | `is_shadowed` para no primeiro acerto, objetos antes dos grupos |
| `tests/shadow_nan.rs` | os dois testes novos, casos 8 e 9 |

**Onde a malha é conferida:** quando o grupo é montado, em `only_valid_triangles`, `src/groups.rs:99`. A caixa só é pulada em `:143-144`, com a folga da spec, `:142`.

**A conferência é mais estreita que a da spec.** Fora dela, a caixa não é pulada: fica mais lento, e a resposta é a da regra. As malhas do repositório vão até 4,96 e passam.

| A caixa não é pulada se | O que acontecia sem isso |
|---|---|
| alguma coordenada passa de 10 | sombra perdida em triângulo de milhares de unidades, com o raio quase no plano dele; acima de 1e150, NaN calado |
| o grupo foi reduzido a menos de um centésimo | NaN calado em escala extrema |
| o triângulo ou o subgrupo tem transform próprio | transform sem inversa deixava de quebrar, calado |
| os lados não batem com os vértices, ou o `w` é infinito | NaN calado |
| filho ou subgrupo direto entrou ou saiu depois | plano ou NaN posto depois saía "sem sombra" |

**Dois efeitos do campo novo em `Groups`:** ele é privado, então quem está fora da biblioteca não monta mais `Groups { ... }` por extenso [leitura]; e entra no `==`: dois grupos de mesmo conteúdo, um montado de uma vez e outro completado depois, passam a ser diferentes (executado pelo revisor). Não vi uso de nenhum dos dois no repositório.

## 4. Previsão e resultado
Previsão escrita às 22:48, antes de mudar `src/`: [forecast-p6.json](forecast-p6.json), sha256 `86b283d72e16...`. Acertou testes, portão, contagem e tempo. Não previu os furos da seção 9.

- **Portão:** `node tools/enki/gate-run.js`, sem previsão: saída 0, APROVADO, 12 `identica`, medida nova. Fontes `eb68402acfa3...`. Rodou depois da última mudança de código. [verificado]
- **Contagem da malha 64x64:** mesma imagem, sha256 `640dc34ef3e5...`. Depois dela, só mudaram dois comentários. [verificado]

| | P5b | Spec, P6 | Medido |
|---|---:|---:|---:|
| Inversas | 25856 | 25276 | 25276 |
| Grupos: `collect` 190190 + `any` 46503 | 280884 | 236693 | 236693 |
| Caixas | 280884 | 236693 | 236693 |
| Objetos em grupo | 160085 | 127230 | 127230 |
| Triângulos | 160085 | 127230 | 127230 |
| `is_shadowed` | 5187 | 5187 | 5187 |
| `shade_hit` | 5694 | 5694 | 5694 |
| `color_at` | 5853 | 5853 | 5853 |

## 5. Testes
`cargo test --locked`: 254 passam, 0 falham, sem avisos. Régua: 22 passam. [verificado]
- Os dois novos falham no código da P5b. Nenhum teste antigo mudou.
- O primeiro deles ganhou seis casos, para os NaN que a caixa pulada calaria: malha gigante, cada lado do triângulo, `w` infinito, escala extrema e subgrupo posto depois.

## 6. A caça da sombra
Programa: [p6-hunt.rs](p6-hunt.rs). Liga a P5b e a P6 no mesmo executável. Sementes novas; 480 mil mundos sorteados em cada, em oito classes, dos quais cerca de 463 mil montam. Cada raio tem três respostas: a antiga, a nova e a da regra da spec, calculada com as formas antigas e sem pular caixa. [verificado]

| Raios | Semente 20270206 | Semente 31337 |
|---|---:|---:|
| Total | 15385752 | 15398216 |
| **Sombra perdida, sombra a mais, NaN calado ou quebra nova, fora da regra** | **0** | **0** |
| Iguais, sem NaN | 13745237 | 13752593 |
| Iguais, com NaN | 735146 | 738923 |
| Quebram nas duas, sem NaN | 633809 | 636308 |
| **O NaN muda, de propósito:** sozinho era "sem sombra" calado, agora quebra | 65602 | 65396 |
| **O NaN muda, de propósito:** quebrava, agora é sombra | 131309 | 129877 |
| **Muda, e a spec não cita:** transform sem inversa quebrava, agora é sombra | 74649 | 75119 |
| Com um `t` exatamente na luz | 2942031 | 2945736 |
| Com um `t` exatamente 0 | 1278441 | 1283126 |

**Duas buscas a mais, com 0 diferença:**
- raio quase no plano e na borda de triângulos grandes, programa do revisor: 230 milhões de raios. Na minha primeira versão, ela perdia 88 sombras;
- grupo com escala extrema: 3 milhões de mundos, 108267 com NaN.

**O que a caça não vê:** malha mudada depois de montada, `w` infinito e escala extrema.

## 7. Erros plantados
30, cada um numa cópia com a sua pasta `target`. Antes de cada erro, a cópia limpa passou nos 254 testes e na caça. O roteiro exigiu a linha `Compiling renderer` em toda compilação. **A caça pega 27; os testes, 22; um escapa dos dois.** [verificado]

| Erro | Testes que falham | Caça |
|---|---:|---|
| luz exatamente na malha: `<` vira `<=` | **0** | sombra a mais |
| ponto exatamente na malha: `>` vira `>=` | **0** | sombra a mais |
| caixa pulada sem folga | **0** | sombra perdida |
| NaN contado como "atrás", na conta da P4 | **0** | pega, pela cor |
| o último `t` decide, e não qualquer um | **0** | sombra perdida |
| plano em grupo: pular qualquer caixa | 3 | pega |
| NaN calado | 2 | pega |
| NaN **depois** de um acerto válido da mesma forma também quebra | **0** | **não pega** |
| filhos ignorados se há subgrupos (R9) | 1 | pega |
| transform do subgrupo ignorado (R3) | 1 | pega |
| transform do grupo ignorado | 6 | pega |
| transform do filho ignorado | 1 | pega |
| grupos sem sombra | 10 | pega |
| subgrupos sem sombra | 5 | pega |
| só o primeiro grupo | 1 | pega |
| só o primeiro filho | 4 | pega |
| sombra pela metade | 6 | pega |
| malha depois da luz tapa | 7 | pega |
| malha atrás do ponto tapa | 14 | pega |
| inversa guardada fora de hora | 4 | pega |
| caixa pulada com o ponto dentro dela | 1 | pega |
| caixa pulada com a luz dentro dela | 1 | pega |
| conferência sem ver os números | 2 | pega |
| conferência só vendo se são finitos | 1 | pega |
| conferência sem contar as partes | 1 | pega |
| conferência sem ver os lados | 1 | pega |
| conferência sem ver o `w` | 1 | **não pega** |
| conferência sem ver a escala | 1 | **não pega** |
| conferência sem ver o transform do triângulo | **0** | pega |
| conferência sem ver o transform do subgrupo | **0** | pega |

O que escapa dos dois não muda resposta conhecida: o revisor procurou, em 30 milhões de raios extremos, uma forma que entregue um acerto válido e depois um NaN, e não achou.

**Tropeços meus**
- A primeira caça deixou passar 4 erros; três eram pontos cegos, e os corrigi.
- Duas rodadas do roteiro não valeram: numa, copiei por cima de pastas já compiladas; na outra, um caminho estava errado. Ele recusou as duas.
- Ao baixar o limite para 10, três conferências do teste novo ficaram vazias, porque usavam z = 30. Corrigi para z = 9,9.

## 8. A malha mudada depois de montada
Executado na P5b e na P6. [verificado], menos as linhas com (r), executadas só pelo revisor.

| O que muda depois | P5b | P6 |
|---|---|---|
| entra um plano ou um NaN direto no grupo | sombra / quebra | igual |
| vértices trocados por NaN | quebra | **sem sombra, calado** |
| triângulo trocado ou movido para antes da luz | sombra | **sem sombra** |
| entra um plano ou um NaN num grupo **de dentro** (r) | sombra / quebra | **sem sombra, calado** |
| `local_bounds` mudado à mão (r) | sombra | **sem sombra** |
| filho trocado, e só o grupo de fora remontado (r) | sombra / quebra | **sem sombra, calado** |

**O jeito certo:** montar de novo o grupo mexido e todos os que o contêm, de dentro para fora. Está no comentário do campo, `src/groups.rs:24-30`.

## 9. Revisão separada
Outro agente, em cópias, em três leituras: a primeira versão e as duas correções. Encerrado antes do portão e da medida de tempo.

| O que achou | O que fiz |
|---|---|
| Sombra perdida em malha válida, com coordenadas de milhares e o raio quase no plano. Nos dois casos que ele refez com conta exata, a P6 estava certa e a P5b, errada; mas a spec promete a resposta de hoje | limite de tamanho, de 10 mil para 10 |
| NaN calado com um lado do triângulo estragado à mão | os lados são conferidos |
| NaN calado com escala extrema no grupo | limite para a direção do raio |
| NaN calado com `w` infinito, na segunda leitura | o `w` é conferido |
| Mexer num grupo de dentro, ou remontar só o de fora, cala o NaN | não dá para ver sem percorrer a malha a cada raio: limite declarado |
| Três conferências do teste novo estavam vazias | corrigidas |
| Números e frases errados neste relatório | reescritos |

Cada correção ganhou um caso no teste, visto falhar sem ela. A exceção é o limite de 10: nenhum teste falha se ele voltar a 10 mil.

**Procurou e não procede**
- sombra a mais: nenhuma, em nenhuma leitura;
- `<`, `>`, a conta da P4, o plano em grupo, filhos e subgrupos: certos no código;
- cerca de 300 milhões de raios mirados na segunda leitura, com escalas de 0,0099 a 1000: 0 diferença;
- grupo vazio, translação enorme, NaN e infinito nos outros campos do triângulo.

**Depois da última leitura,** mudei só dois comentários, os que ele pediu. **Não conferiu:** portão, contagem, tempo, CI e este relatório na forma final.

## 10. Tempo de render
Ryzen 9 9900X, 24 threads, Windows 11, Rust 1.98.1. Um bloco só, no fim, com a gravação pausada. Rodízio `ABC BCA CAB ACB CBA BAC`, conferido pelo roteiro antes de medir; uma medida jogada fora por cena. `render_ms`, em ms; entre parênteses, a posição. [verificado]

| Cena | Versão | Rodadas 1 a 6 (posição) | Mediana | Total: mediana | Contra a P5b: mediana (menor a maior) |
|---|---|---|---:|---:|---:|
| `cena_video` 1920x1080 | P5b | 1042(1) 1048(3) 1033(2) 1036(1) 1037(3) 1049(2) | 1040 | 1260 | |
| | P5b, controle | 1064(2) 1053(1) 1038(3) 1033(3) 1049(2) 1055(1) | 1051 | 1273 | +0,6% (-0,3 a +2,1) |
| | **P6** | 834(3) 823(2) 813(1) 818(2) 819(1) 815(3) | **818** | 1037 | **-21,2%** (-22,2 a -20,0); piso -17% |
| `librarian_measure` 3840x2160 | P5b | 831(1) 833(3) 836(2) 830(1) 831(3) 829(2) | 831 | 961 | |
| | P5b, controle | 837(2) 834(1) 849(3) 835(3) 833(2) 832(1) | 834 | 966 | +0,4% (+0,1 a +1,5) |
| | **P6** | 719(3) 714(2) 712(1) 710(2) 707(1) 712(3) | **712** | 840 | **-14,4%** (-15,0 a -13,4); piso -10% |

- Os PNG são iguais em todas as rodadas, em cada cena.
- **O controle quase sempre mais lento** é o sinal que a spec manda mostrar antes de concluir sobre um ganho pequeno. Ele e a P5b são o mesmo arquivo executável. A diferença caiu: era de 2,2% a 3,9% nos blocos antigos. Não sei a causa. Na P7, a `cena_video` só deve ganhar 6%: ali pesa mais.

## 11. Decisões (respondidas: (a) nas três; D-47, D-48 e D-49)

### Decisão 1. A malha mudada depois de montada
- **O que é:** os casos da seção 8. Antes davam a resposta certa; agora a sombra some, sem aviso.
- **Analogia:** a caixa de mudança foi conferida e lacrada. Quem troca o conteúdo sem refazer a etiqueta engana quem só lê a etiqueta.
- **Opções:** (a) aceitar, e corrigir o texto da spec, que hoje só fala em trocar triângulos. (b) Fechar os campos de `Groups`, para ninguém mudar sem remontar: resolve, mas muda a API e testes antigos.
- **Recomendo (a)** agora, e rever a (b) no passo 5, que mexe nos grupos.

### Decisão 2. O objeto com transform sem inversa
- **O que é:** um objeto achatado ou minúsculo demais (D-40) quebrava o programa em qualquer raio de sombra que o visitasse. Agora, se outro objeto já tapa a luz, ele nem é visitado. Com a luz livre, continua quebrando.
- **Analogia:** quem acha a chave na primeira gaveta não descobre que a terceira está emperrada.
- **Opções:** (a) aceitar e escrever na spec como terceira exceção. (b) Visitar todos só para conferir: desfaz o ganho da P6.
- **Recomendo (a):** é a mesma lógica que você aprovou para o NaN na D-34, e a resposta "sombra" está certa.

### Decisão 3. Os testes que faltam
- **O que é:** sete erros só são pegos pela caça, e o limite de 10 não tem teste que o segure.
- **Analogia:** o alarme existe, mas só toca quando alguém o testa.
- **Opções:** (a) um commit só de testes antes da P7, como na D-46; a contagem de 254 muda. (b) Deixar como está.
- **Recomendo (a).**

## 12. O que você valida

| Abra | O que deve aparecer | O que significa se bater |
|---|---|---|
| `src/intersection.rs:121` | a mensagem `t NaN no raio de sombra` | o NaN antes de um acerto válido quebra |
| `src/intersection.rs`, a linha seguinte | `t > 0. && t < limit` | luz e ponto exatamente na malha não dão sombra, como antes |
| `src/groups.rs:142-144` | a folga `1e-6 * (1. + limit)` e as duas condições | a caixa só é pulada com folga e confiança |
| `src/groups.rs:99-106` | triângulo, sem transform, até 10, lados certos | é aqui que a malha é conferida |
| `git status` | quatro arquivos de `src/`, `tests/shadow_nan.rs` e `docs/` | nada mais mudou |

**Executado por mim:** CI (consulta), testes, contagem, caça, as duas buscas, 30 erros, portão, tempo. **Só pelo revisor:** o que as seções 3, 7, 8 e 9 dizem. **Só lido:** o que está marcado [leitura]. **Ninguém conferiu:** a P6 no Linux.

## 13. Tempo gasto
Das 22:46 às 23:35, cerca de 50 minutos: 21 do revisor, parte em paralelo, e menos de 1 da medida.

## 14. Commit proposto
Arquivos: `src/bounds.rs`, `src/groups.rs`, `src/intersection.rs`, `src/world.rs`, `tests/shadow_nan.rs` e `docs/`.
```
Passo 3, P6: a sombra para no primeiro acerto valido (D-34)
```
O estado, a passagem, o texto das decisões acima e a contagem de 254 no `CLAUDE.md` entram no mesmo commit, depois do "validado". Sem push.
