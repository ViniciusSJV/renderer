# Passo 1, documentação, Parada 2: a spec

**Data:** 2026-12-29. **Estado:** validada em 2026-12-29; ficam a região em números e as imagens no CI.
**Escopo:** a [spec](../../plan/spec-01-gate.md) e as decisões D-12 a D-17. Nenhum código mudou, nada foi instalado, sem commit nem push. Não começou: a P1.

Legenda: **[verificado]** li ou executei nesta sessão; **[leitura]** interpretação minha; **[previsão]** escrito antes de medir.

## 1. Riscos
1. **O GitHub não publica, nas páginas que consultei, até quando `ubuntu-24.04` e `windows-2025` serão oferecidos.** Os dois nomes existem hoje. [verificado] O 24.04 já não é o Ubuntu mais novo; pela regra deles, deve começar a sair quando houver outro acima do 26.04. [leitura]
2. **As imagens do GitHub trazem Rust 1.100.1.** O CI baixa o 1.98.1 na máquina deles, a cada execução. [verificado] a versão
3. **O medidor definitivo ainda não existe.** O ensaio usou um protótipo, com uma execução por cena e só o hash.

## 2. O que mudou

| Arquivo | Conteúdo |
|---|---|
| `docs/plan/spec-01-gate.md` | a spec |
| `docs/plan/decisions/step-01.md`, `decisions.md` | D-12 a D-17, tiradas da caixa sem reinterpretar |
| `docs/plan/inbox.md` | vazia; próximo número, D-18 |
| `CLAUDE.md` | erro grave 1 cita a cor infinita (D-15) |
| `docs/plan/plan.md`, `status.md`, `handoff.md` | link da spec, decisões e situação atual |

## 3. O que mudou em relação ao esboço

| Esboço (Parada 1) | Spec | Por quê |
|---|---|---|
| `refs/` na raiz | `tools/ruler/refs/` | o portão para com erro se uma pasta de `cases` não existe [verificado] `tools/enki/gate-run.js`, `originalHash` |
| a troca não pode vir com `src/`, `caps/`, `.obj`, `Cargo.*` ou `tools/` | só pode vir com a linha de base, `docs/` e `CLAUDE.md` | lista do que pode é mais segura que lista do que não pode |
| CI numa parada própria | junto da régua, na P3 | ele só roda no push, que vem depois da P3 |
| aviso de cor inválida junto da régua | parada própria, P2 | é código do produto |
| dois jobs | `testes`, `regua`, `sistemas` e `historico` | no push da D-17, o nome do job diz o que falhou |

## 4. O teste do portão
Com o `gate-run.js` real, numa cópia temporária [verificado]:

| Momento | Resultado |
|---|---|
| Sem referência | saída 3, 12 `sem_referencia` |
| Referências gravadas, base gravada, portão de novo | `APROVADO`, saída 0 |
| Erro em `src/triangle.rs:79`: `cargo test` | 212 passam, 0 falham |
| Erro em `src/triangle.rs:79`: portão | `REPROVADO`, saída 1, só a `cena_video` |
| Tentar gravar a base com o erro | recusado |

## 5. Onde tive de adivinhar
- O tempo no GitHub, e se 30 minutos por job bastam.
- Que os dois sistemas vão concordar nas 12 cenas.
- Que o repositório é público, com máquinas de 4 núcleos. A pessoa confirmou.

## 6. Limites
- **Revisão separada:** não houve, porque não há código. A releitura foi do próprio autor.
- O merge temporário do GitHub foi ensaiado como um merge comum.

## 7. O que você valida

| Abra | O que deve aparecer | O que significa se bater |
|---|---|---|
| `docs/plan/decisions/step-01.md` | D-12 a D-17 | as suas decisões foram registradas como você disse |
| Spec, "Paradas" | previsão, conferência no olho e revisor em cada uma | dá para julgar cada parada |
| Spec, tabela do push | um só vermelho aceito | é a condição da D-17 |
| Spec, "O menor tamanho" | três itens, com a recomendação | você concorda com o que fica |
| `CLAUDE.md:17` | "cor NaN ou infinita" | a D-15 virou regra |

## 8. Commit proposto
Arquivos: os da seção 2 e a pasta `docs/reports/documentation-01/`.
```
Spec do passo 1: CI, imagens de referencia e portao, com as decisoes D-12 a D-17
```
Espera o seu "validado". O push espera o seu pedido.
