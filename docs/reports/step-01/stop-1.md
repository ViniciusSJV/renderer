# Passo 1, Parada 1: correções

**Data:** 2026-12-29. **Estado:** validada em 2026-12-29.
**Escopo:** só a P1 da [spec](../../plan/spec-01-gate.md): o `cap6` e o teste do fim de linha do PPM. Não começaram: P2, P3 e P4.

Legenda: **[verificado]** li ou executei nesta sessão; **[leitura]** interpretação minha; **[previsão]** escrito antes de medir.

## 1. Resumo
Nenhum erro grave. Só o `cap6` mudou, como previsto, e ficou com os mesmos bytes do `cap6.ppm` versionado. As outras 11 cenas saem com os mesmos bytes. 212 testes passam, sem avisos.

## 2. Ponto de partida

| O quê | Esperado | Achado |
|---|---|---|
| Commit | o da spec, `26dff0b`, no ramo `enki` | igual |
| Árvore | limpa | limpa |
| Remoto | sem commit novo | nada novo depois do `git fetch`; não há ramo `enki` lá |
| Linha de base | não existe | não existe |

## 3. O que mudou

| Arquivo | O que mudou |
|---|---|
| `caps/cap6.rs:53-54` | a esfera deixa de estar fixa na sombra (`true` para `false`), com o comentário da D-13 |
| `src/canvas.rs:224-231` | o teste confere o último byte do PPM gerado; antes comparava um valor com ele mesmo |

Nenhuma função do programa mudou em `src/`: a mudança ali é só no teste.

## 4. Previsão e resultado
- **Previsão:** [forecast-p1.json](forecast-p1.json), sha256 `986566b8...`, escrita às 18:15:51, antes de mudar o código. Traz os hashes da medição (`documentation-01/stop-1.md`, seção 13), com o `cap6` no valor corrigido.
- **Resultado:** 12 cenas, 0 fora da previsão. [verificado]
- **Portão:** não existe ainda; nasce na P3. Usei o protótipo do medidor, fora do repositório, e uma segunda comparação que não depende dele: os arquivos gravados, byte a byte.

| Cena | Hash previsto e obtido | Arquivo, antes e depois |
|---|---|---|
| `cap4` | `1a0d9527d7c5` | bytes iguais |
| `cap5` | `532139b29cd3` | bytes iguais |
| **`cap6`** | **`b5c787b01ea4`** (antes, `bb7ff1a9d811`) | **mudou**; bytes iguais ao `cap6.ppm` versionado |
| `cap7` | `b208ed3bdd3f` | bytes iguais |
| `cap9` | `8ec6e585702f` | bytes iguais |
| `cap10` | `67d0cdcb6d89` | bytes iguais |
| `cap11` | `80832ba5d43b` | bytes iguais |
| `cap12` | `95577c72ae8a` | bytes iguais |
| `cap13` | `8ce703b4d506` | bytes iguais |
| `cap14` | `7082ae902dcb` | bytes iguais |
| `cap15` | `3c928d7aa128` | bytes iguais |
| `cena_video` 480x270 | `d07032c21675` | bytes iguais |

`cap6.ppm`, versionado e gerado agora: sha256 `11b2a978bb44...`. [verificado]

## 5. Testes
`cargo test --locked`: saída 0; 212 passam (208 da biblioteca e 4 em `tests/`), 0 falham, 0 ignorados, 0 avisos. [verificado]

**O teste corrigido falha quando deve.** Em duas cópias, tirei o último byte do PPM em `to_ppm`: [verificado]

| Teste `ppm_files_terminated_by_newline` | PPM normal | PPM sem o fim de linha |
|---|---|---|
| antigo | passa | **passa** (o defeito) |
| corrigido | passa | **falha**: achou 48, o caractere "0"; esperava 10, o fim de linha |

Outros dois testes, `set_ppm_pixel_data` e `splitting_long_lines_in_ppm`, já falhavam nesse caso.

## 6. Limites
- Só Windows. No Linux, a pessoa mediu fora daqui que o `cap6` com `false` sai igual ao versionado.
- O teste confere só o último byte, num PPM de 5x3. Ele passa com um PPM sem pixels ou com o fim de linha duplicado; quem pega esses casos são `set_ppm_pixel_data` e `splitting_long_lines_in_ppm`.
- Um defeito que só tirasse o fim de linha de imagem larga (acima de 100) passaria nos 6 testes do canvas. É fabricado: o código de hoje não o tem. **A régua também não o pega:** ela compara pixels, e a falta do fim de linha não muda nenhum. Verificado com o protótipo: `cap6` e `cap7` sem o fim de linha saem idênticas.

## 7. Revisão separada
Feita por outro agente, que não participou da mudança e compilou cópias próprias. **Não quebrou a imagem nem o teste. Achou um defeito pequeno, já corrigido.**

| O que ele tentou | Esperado | Obtido |
|---|---|---|
| 12 cenas, antes e depois, byte a byte | só o `cap6` muda | só o `cap6` muda |
| Hashes com 2 threads e 2 cenas por vez | 12 batem | 12 batem |
| Tirar o último byte do PPM | o teste novo falha | falha |
| PPM sem pixels, ou com fim de linha duplicado | o teste falha | **ele passa**; os outros dois testes do PPM falham |
| Tirar o fim de linha só em imagem larga | algum teste falha | **os 6 testes do canvas passam** |
| `cap6` com a sombra calculada de verdade | mesma imagem | bytes iguais |

- **Defeito, gravidade baixa, corrigido:** o meu comentário em `caps/cap6.rs:53` dizia que nada fica entre a esfera e a luz. É falso: a própria esfera tapa a luz no lado de trás, em 18% dos pontos medidos por ele. O `false` está certo por outro motivo: ali `lighting` já devolve só a luz ambiente (`src/materials.rs:65-67`, conferido por mim). Depois da troca do comentário, repeti tudo: 212 testes passam, 12 de 12 hashes na previsão, `cap6` igual ao versionado. Ele não leu o comentário novo, que é a sugestão dele.
- **Alarmes falsos, descartados por ele:** o aviso de fim de linha do Git; a sombra própria do `cap6`; previsão escrita depois do código; mudança fora do escopo.
- **Discordâncias com o relatório:** faltava a consequência do limite do teste (seção 6, incluída) e o aviso da linha deslocada (seção 9, incluído).
- **O que ele não conferiu:** o Linux; a aparência da imagem.

## 8. Decisão
### Decisão 1. Testar o fim de linha também numa imagem larga
- **O que é:** o caso que escapou dos 6 testes.
- **Analogia:** testar a porta só com gente baixa.
- **Opções:** (a) deixar como limite escrito; custo zero. (b) acrescentar um PPM largo, por exemplo 500x2, ao teste; poucas linhas, mas sai do que você autorizou para a P1.
- **Recomendo (a):** o defeito não existe hoje.
- **Decidido (a pessoa, 2026-12-29): (a).** Fica como limite escrito. A recomendação original contava com a régua para pegar o caso; estava errada e foi corrigida (seção 6).

## 9. O que você valida

| Abra | O que deve aparecer | O que significa se bater |
|---|---|---|
| `caps/cap6.rs:54` | `false` no fim da chamada. A spec diz `:53`; o comentário novo empurrou uma linha | a esfera saiu da sombra fixa |
| a imagem do `cap6` | esfera com luz, brilho e lado escuro | a correção tem o efeito certo |
| `src/canvas.rs:230` | `assert_eq!(ppm.last(), Some(&b'\n'))` | o teste olha o PPM gerado |
| Seção 5 | "corrigido" falha sem o fim de linha | é a sua condição da D-13 |

## 10. Tempo
Cerca de 5 minutos, do ajuste dos documentos da spec até aqui, com o commit dela e a revisão separada.

## 11. Commit proposto
Arquivos: `caps/cap6.rs`, `src/canvas.rs`, `docs/reports/step-01/`, `docs/plan/status.md`, `docs/plan/handoff.md`.
```
Passo 1, P1: cap6 sem sombra fixa e teste do fim de linha do PPM que falha de verdade
```
Espera o seu "validado". O push espera o seu pedido.
