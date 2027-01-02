# Plano

**Estado:** validado em 2026-12-29. O passo 6, a página web, saiu em 2026-12-31 (D-38).

## Princípios
- **O que o projeto é e o que não faz:** [CLAUDE.md](../../CLAUDE.md) (D-4).
- **Erro grave:** a lista está no [CLAUDE.md](../../CLAUDE.md) (D-6).
- **Régua** (D-7): cenas renderizadas pelo código do commit, comparadas pixel a pixel com a referência, com tolerância zero. O CI roda em Linux e Windows (D-8).

## Os passos
Nenhum passo começa sem spec validada e autorização.

| Passo | Objetivo (uma frase) | Decisões | Depende de | Tamanho |
|---|---|---|---|---|
| 1. [CI, referências e portão](spec-01-gate.md) | Guardar as imagens como são hoje, com o erro da câmera anotado, e avisar quando uma mudar | D-1, D-6 a D-8, D-12 a D-18 | nada | completo: cria a linha de base |
| 2. [Câmera](spec-02-camera.md) | Corrigir a matriz da câmera (R1) e o zoom que abre quando ela inclina, com as mudanças de imagem previstas | D-1, D-19 a D-26 | 1 | completo: muda imagens |
| 3. [Performance](spec-03-speed.md) | Renderizar mais rápido, com a imagem idêntica | D-2, D-4, D-23, D-27 a D-37, D-39, D-41 a D-54 | 1, 2 | completo: toca o caminho de toda imagem |
| 4. Sombra do vidro | O vidro deixa de fazer sombra de objeto opaco; inclui R2. Revê a regra da sombra do passo 3 e mede o tempo de novo | D-3, D-36, D-54 | 1, 2, 3 | completo: muda imagens |
| 5. Capítulo 16, CSG | Unir, cruzar e subtrair formas; inclui R5 e R6. **Nenhuma cena nova da régua pode olhar na direção do `up`** (D-26) | D-3, D-26, D-40, D-47, D-51, D-54 | 1; R2 (passo 4) pesa nos sólidos de vidro | completo: muda o tipo `Object` |

O mapa foi escrito com a ordem antiga, sem o passo da câmera: onde ele diz passo 2, 3 ou 4, leia 3, 4 ou 5. O passo 5 dele é a página web, que saiu.

## Em aberto
Decidido só na hora de cada passo, sem recomendação antes:
- passo 4: o tipo de sombra do vidro. A sombra de hoje para no primeiro acerto e supõe objeto opaco (D-36);
- passo 5: conferir na spec se o CSG pode gerar pedaços pequenos. Objeto na escala 0.02 quebra o programa (D-40).

## Depois
Nada registrado. A página web saiu do plano (D-38); não está na fila.
