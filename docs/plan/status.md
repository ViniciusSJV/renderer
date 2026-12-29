# Estado em uma página

**Atualizado em:** 2026-12-29. Limite: 150 linhas. O histórico fica nos relatórios.

## Próximo trabalho
1. Passo 1, P3 da [spec](spec-01-gate.md): validada. Falta: o pedido de push da D-17; depois do CI, a P4.

## Em andamento
| Parada | O quê | Estado |
|---|---|---|
| Passo 1, P3 | [régua e CI](../reports/step-01/stop-3.md) | validada; o hash entra no próximo commit |
| Passo 1, P2 | [aviso de cor inválida](../reports/step-01/stop-2.md) | validada, `b58fb0b`, sem push |
| Passo 1, P1 | [correções](../reports/step-01/stop-1.md) | validada, `52583b5`, sem push |
| Passo 1, documentação | [medição](../reports/documentation-01/stop-1.md), [spec](../reports/documentation-01/stop-2.md) | validada, `26dff0b`, sem push |

## Fechados
| Passo | Data | Commit e CI | Relatórios |
|---|---|---|---|
| Preparação, P2 (base) | 2026-12-29 | `49b18d0`, sem push; não há CI | [base](../reports/step-00/stop-2.md) |
| Preparação, P1 (mapa) | 2026-12-29 | `897a821`, sem push; não há CI | [mapa](../reports/mapping/01-render-flow.md) |

## Congelado
Lista no [CLAUDE.md](../../CLAUDE.md).

## Para acompanhar
Nenhum é corrigido fora do passo indicado (D-3). Provas no [mapa](../reports/mapping/01-render-flow.md).

**Ligados por decisão da pessoa**

| Defeito | Onde | Passo |
|---|---|---|
| R1: a câmera usa `-forward.x` no lugar de `-forward.y`; um teste protege o erro | `src/transformations.rs:18`, `:78` | 2 |
| R2: em malha, a luz não sai do vidro | `src/intersection.rs:88-93` | 4 |
| R3: o vidro faz sombra de objeto opaco | `src/world.rs:101-105` | 4 |
| R5: a rotação do grupo não chega à normal | `src/object.rs:35-41` | 5 |
| R6: caixa de grupo errada para formas grandes | `src/object.rs:170-173` | 5 |

**Passo proposto pelo agente e validado com a base**

| Defeito | Onde | Passo |
|---|---|---|
| R4: 5 das 11 imagens dos capítulos não saem iguais hoje | seção 4 do mapa | 1 |
| `cap7` grava `cap8.ppm` (fica como está, D-13) | `caps/cap7.rs:72` | nenhum |
| O fim de linha do PPM só é testado em imagem pequena; a régua só vê a falta do último | `src/canvas.rs:225` | nenhum; limite aceito na P1 |
| Sem teste de malha suave nem de grupos no mundo | `src/obj.rs:158`, `src/world.rs:39` | 3, antes de mexer |
| Transform mudado depois de `World::new` é ignorado | `src/world.rs:30-33` | 3 |
| `t` NaN quebra a ordenação | `src/intersection.rs:115` | 3 |
| Esfera com raio diferente de 1 sai com o tamanho errado | `src/sphere.rs:36` | 5 |
| Tampa do cone errada fora da altura 1 (muda o `cap14`) | `src/cone.rs:30` | 5 |
| Cone: ponto errado em raio paralelo à lateral | `src/cone.rs:73` | 5 |
| Objeto muito pequeno (escala 0.02) quebra o programa | `src/matrix.rs:190`, `:195-197` | 6 |
| Cor NaN ou infinita vira 0 ou 1 na imagem; o aviso existe desde a P2 (D-15) | `src/color.rs:26` | a conta que gera a cor inválida, 6 |

**Efeito no Librarian, a tratar na spec do passo**
- Os passos 2 e 4 devem mudar as imagens de `librarian_measure*`, cujo hash o Librarian guarda, mesmo sem tocar nos arquivos dele. [previsão] `src/bin/librarian_measure.rs:1-3`, `:67`
- Os `count!()` ficam nas funções que o passo 3 vai acelerar. [verificado] `src/object.rs:30`, `src/triangle.rs:39`

## Medidas que valem hoje
| O quê | Resultado | Quem mediu |
|---|---|---|
| Linux e Windows, commit `e38254b`: vidro-4k (`librarian_measure`), `cena_video` em 1920x1080 e `cap11` | mesmo SHA256 | a pessoa, fora daqui; não conferido pelo agente |
| Linux x86-64, commit `e38254b`: `cap4`, `cap5`, `cap12` a `cap15` | iguais às imagens versionadas, como no Windows | a pessoa, fora daqui; não conferido pelo agente |
| Linux x86-64, commit `e38254b`: `cap6` com `false` | igual ao `cap6.ppm` versionado, como no Windows | a pessoa, fora daqui; não conferido pelo agente |
| Linux x86-64, commit `e38254b`: `cap7`, `cap9`, `cap10` contra as versionadas | mesma contagem de pixels diferentes do Windows: 52, 18 e 3,1%. Contagem igual não prova pixels iguais | a pessoa, fora daqui; não conferido pelo agente |
| `cena_video` em 480x270 no Linux | não comparada; o CI compara no push da D-17 | |
| Portão deste projeto, Windows, 24 threads | saída 3: 12 cenas `sem_referencia`, hashes iguais aos da P2; cerca de 54 s | agente, 2026-12-29 |
| `cena_video` em 2048x1080, 24 threads, Windows | cerca de 9,5 s; bytes iguais em duas execuções | agente, 2026-12-29 |

## Dados fora do Git
Nenhum. Os `.obj` estão versionados.
