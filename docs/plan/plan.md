# Plano

**Estado:** validado em 2026-12-29.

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
| 3. Performance | Renderizar mais rápido, com a imagem idêntica | D-2, D-4, D-23 | 1, 2; **só começa com medida nova de tempo e contagem, feita no commit que fechar o passo 2** | completo: toca o caminho de toda imagem |
| 4. Sombra do vidro | O vidro deixa de fazer sombra de objeto opaco; inclui R2 | D-3 | 1, 2 | completo: muda imagens |
| 5. Capítulo 16, CSG | Unir, cruzar e subtrair formas; inclui R5 e R6. **Nenhuma cena nova da régua pode olhar na direção do `up`** (D-26) | D-3, D-26 | 1; R2 (passo 4) pesa nos sólidos de vidro | completo: muda o tipo `Object` |
| 6. Página web | Montar a cena com three.js e gerar a imagem com este render. **Não fecha sem resolver a câmera que olha na direção do `up`** (D-26); até lá, nenhuma cena nova da régua olha assim | D-4, D-26 | 1, 2 | completo: cria um contrato, o formato da cena |

O mapa foi escrito com a ordem antiga, sem o passo da câmera: onde ele diz passo 2, 3, 4 ou 5, leia 3, 4, 5 ou 6.

## Em aberto
Decidido só na hora de cada passo, sem recomendação antes:
- passo 4: o tipo de sombra do vidro;
- passo 6: servidor local ou WebAssembly;
- passo 6: a câmera que olha na direção do `up`, com mensagem de erro ou com a vista de cima funcionando. Quem decide é a pessoa (D-26).

## Depois
Nada registrado.
