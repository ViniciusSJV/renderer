# Mapa 01: o fluxo de um render

**Data:** 2026-12-29. **Fase:** start, Parada 1. **Estado:** aguarda validação.
**Escopo:** só mapear. Nenhum código mudou, nenhum passo começou.

Legenda: **[verificado]** li ou executei nesta sessão; **[leitura]** interpretação minha; **[previsão]** escrito antes de medir.
As sondas foram programas de teste numa pasta temporária, que não vai para o repositório. O resultado de cada uma está no texto.

## 1. O que está errado ou arriscado

Nada aqui foi corrigido. Cada item precisa de uma decisão, no passo que o tocar.

| # | Achado | Onde | Toca os passos |
|---|---|---|---|
| R1 | **A câmera tem um erro na matriz, e um teste o protege.** A terceira linha usa `-forward.x` no lugar de `-forward.y`. O teste espera -0.35857 onde a conta com `-forward.y` dá +0.59761. Olhando reto para baixo, o programa quebra (matriz sem inversa). [verificado] | `src/transformations.rs:18`, `src/transformations.rs:78` | 1, 5 |
| R2 | **Em malha, a luz não "sai" do vidro.** A saída é achada comparando o objeto inteiro, e cada triângulo é um objeto. Na sonda, a esfera sai com n1=1.5 e n2=1; o teapot e um cubo em malha saem com n1=1.5 e n2=1.5. [verificado] | `src/intersection.rs:88-93` | 1, 2, 3, 4 |
| R3 | **O vidro bloqueia a luz como objeto opaco.** Qualquer acerto antes da luz vira sombra; o material não é consultado. Confirmado com uma esfera de `transparency=1`. [verificado] | `src/world.rs:101-105` | 3 |
| R4 | **Das 11 imagens que os capítulos regravam, 5 já não saem iguais hoje** (tabela na seção 4). [verificado] | `caps/` | 1 |
| R5 | **O transform do grupo não chega à normal.** No teapot girado 90 graus, a normal do mesmo ponto sai (-0.87, 0.49, -0.09) pelo grupo e (-0.16, 0.43, 0.89) com o transform nos vértices. `load_bvh_smooth` contorna isso; `load_bvh` não. [verificado] | `src/object.rs:35-41`, `src/obj.rs:52-54`, `src/obj.rs:165-171` | 4, 5 |
| R6 | **Caixas de grupo erradas para formas grandes.** Cone, cilindro, plano e cubo usam sempre -1 a 1. Um cilindro de 0 a 2, em y=1.5, tem 2 acertos sozinho e 0 dentro de um grupo. Nenhuma cena atual põe essas formas em grupo. [verificado] | `src/object.rs:170-173` | 4, 5 |

Defeitos menores, também sem correção:

- `Sphere::new` com raio 2 responde como raio √2: a conta subtrai `radius`, não `radius²`. As cenas usam raio 1 com escala. [verificado] `src/sphere.rs:36`
- A tampa do cone só vale para altura ±1: compara com `|y|`, não `y²`. No cone de altura 2, um raio em x=1.8 não acerta a tampa. O `cap14` usa esse cone. [verificado] `src/cone.rs:30`, `caps/cap14.rs:53-55`
- Raio paralelo à lateral do cone: o ponto calculado, (0, 0.25, -0.75), não está no cone. A equação `b*t + c = 0` pede `-c/b`. [verificado] `src/cone.rs:73`
- Mudar o transform de um objeto depois de `World::new` não tem efeito na interseção: a inversa antiga continua guardada. [verificado] `src/world.rs:21`, `src/world.rs:30-33`
- Escala 0.02 nos três eixos quebra o programa: o determinante, 8e-6, é tratado como zero. [verificado] `src/matrix.rs:190`, `src/matrix.rs:195-197`
- Um `t` inválido (NaN) quebra a ordenação; uma cor NaN vira 1.0 sem aviso. [verificado] `src/intersection.rs:115`, `src/color.rs:26`
- O teste do fim de linha do PPM compara o valor esperado com ele mesmo; nunca falha. [verificado] `src/canvas.rs:232`

## 2. Ponto de partida

| O quê | Esperado | Achado |
|---|---|---|
| Ramo e commit | `enki`, `e38254b`, vindo da `master` | iguais; `master` e a cópia local de `origin/master` no mesmo commit [verificado] |
| Árvore | limpa | limpa [verificado] |
| Testes | não informado | 212 passam (208 da biblioteca, 4 em `tests/`), 0 falham, 0 avisos [verificado] |
| Ferramentas | não informado | Rust 1.98.1, Windows, 24 threads; não há `rust-toolchain` nem `.github/` [verificado] |

## 3. O fluxo, de `cena_video` até o PNG

1. **Argumentos.** Saída, largura (2048) e altura (1080). [verificado] `src/bin/cena_video.rs:48-51`
2. **Malhas.** Dois teapots e a Suzanne, por caminho relativo: só roda numa pasta que tenha os `.obj`. [verificado] `src/bin/cena_video.rs:70-86`
   - Lê o arquivo, leva os vértices ao lugar final e calcula as normais. [verificado] `src/obj.rs:55-112`, `src/obj.rs:158-162`
   - Divide em metades até ter no máximo 8 triângulos por folha (BVH, a árvore de caixas). [verificado] `src/obj.rs:123-155`
3. **Chão, parede e bolinhas.** Sorteio com sementes fixas, 2026 e 31. Saem 17 bolinhas; os dois laços juntos permitem até 18. [verificado] `src/bin/cena_video.rs:95-156`
4. **Mundo.** Objetos com inversa guardada, grupos à parte e duas luzes. [verificado] `src/world.rs:11-26`, `src/bin/cena_video.rs:158-165`
5. **Câmera.** Usa `view_transform` (R1) e guarda a inversa; profundidade 4. [verificado] `src/bin/cena_video.rs:167-170`, `src/camera.rs:65`, `src/camera.rs:70-74`
6. **Render.** Um raio por pixel, sem antisserrilhado, em paralelo; cada pixel trava a tela inteira para gravar. [verificado] `src/camera.rs:95-108`
7. **Cor de um raio.** [verificado] `src/world.rs:109-119`
   - Interseção com todos os objetos e grupos, e ordenação de todos os acertos. `src/world.rs:28-43`, `src/groups.rs:86-101`, `src/intersection.rs:114-117`
   - Primeiro acerto com `t > 0`. `src/intersection.rs:119-126`
   - Normal, pontos deslocados e índices n1/n2 (R2). `src/intersection.rs:22-46`, `src/intersection.rs:76-105`
8. **Luz e sombra.** Para cada luz, um raio de sombra (R3) e a iluminação de Phong; na sombra sobra só o ambiente. [verificado] `src/world.rs:48-52`, `src/materials.rs:43-81`
9. **Reflexo e refração.** Chamam o item 7 de novo; Fresnel só quando há os dois. [verificado] `src/world.rs:53-90`
10. **PNG.** Limita a cor a 0..1, arredonda para 8 bits, sem correção de gama, e codifica RGBA. [verificado] `src/canvas.rs:94-120`
11. **Gravação** e linha de tempo no formato do Librarian. [verificado] `src/bin/cena_video.rs:175-177`

**Medidas** [verificado]
- 2048x1080, duas vezes: 9,49 s e 9,47 s, com PNG de bytes iguais (sha256 `a89f4e1d...`).
- 512x270: 1 thread em 11,46 s, 24 threads em 0,59 s, com bytes iguais. O número de threads não mudou a imagem.

## 4. Imagens versionadas contra o código de hoje

Rodei os 13 programas de `caps/` fora do repositório e comparei com o conteúdo do commit. [verificado]

| Gerada por | Imagem | Resultado |
|---|---|---|
| `caps/cap4.rs:30` | `cap4.ppm` | bytes iguais |
| `caps/cap5.rs:45` | `cap5.ppm` | bytes iguais |
| `caps/cap12.rs:80` | `cap12.png` | bytes iguais |
| `caps/cap13.rs:170` | `cap13.png` | bytes iguais |
| `caps/cap14.rs:99` | `cap14.png` | bytes iguais |
| `caps/cap15.rs:58` | `cap15.png` | bytes iguais |
| `caps/cap9.rs:63` | `cap9.ppm` | 18 pixels, diferença máxima 1 |
| `caps/cap7.rs:72` | `cap8.ppm` (o programa do 7 grava o arquivo do 8) | 52 pixels, máxima 1 |
| `caps/cap10.rs:75` | `cap10.ppm` | 3,1% dos pixels, máxima 101 |
| `caps/cap11.rs:68` | `cap11-final-fresnel-effect.png` | 17,1%, máxima 179 |
| `caps/cap6.rs:62` | `cap6.ppm` | 49,0%, máxima 250; o programa fixa "na sombra" em `caps/cap6.rs:53` |

- `cap1` grava `cap1.ppm`, que não é versionado; `cap3` só escreve na tela. [verificado] `caps/cap1.rs:31`, `caps/cap3.rs:8-19`
- Nenhum programa atual grava com o nome destas: `cap2.ppm`, `cap7.ppm`, `cap8-bug.ppm`, `cap10.png`, `cap11-reflection.png`, `cap11-reflection.ppm`, `cap11-reflection-4K.png`, `cap11-refraction.png`, `cap11-with-more-than-one-light-source.png`, `cap15-groups.png`, `teapots-4k.png`, `cena-4k-formas-aa.png`. [verificado] Busca de texto em `caps/` e `src/bin/`; ela não pega nome passado por argumento, como em `src/bin/cena_video.rs:49`.
- Duas dessas abrem o README. [verificado] `README.md:35`, `README.md:37`

## 5. O que cada passo toca e o que pode quebrar

### Passo 1: CI, imagens de referência e portão
**Toca:** `.github/`, `.gitattributes`, imagens de referência e um comparador, que faltam hoje. Já existem dois testes com hash de cena, com cor arredondada a 1e-5. [verificado] `src/camera.rs:328-355`, `src/camera.rs:370-392`

**Pode quebrar:**
- A referência congelaria R1 e R2 como "certos". [leitura] `src/transformations.rs:18`, `src/intersection.rs:88-93`
- Windows e Linux podem dar imagens diferentes: `tan`, `sin`, `cos` e `powi` não garantem os mesmos bits entre sistemas. Não medi no Linux. [previsão] `src/camera.rs:39`, `src/matrix.rs:143-161`, `src/materials.rs:76`
- Os PPM e OBJ estão com CRLF na pasta e LF no commit (`core.autocrlf=true`), e o programa grava LF: comparar o arquivo da pasta por hash falha sem motivo real. [verificado] `.gitattributes:1-5`, `src/canvas.rs:34`
- O `.gitattributes` tem regras do Librarian (`-text`); regra geral nova só pode entrar acima delas, porque a última vence. [leitura] `.gitattributes:1-5`
- Arquivos em `src` e `tests` entram nas fontes do Librarian. [verificado] `ai/acervo/renderer-sources.json:3`

### Passo 2: performance, com imagem idêntica
**Toca, por leitura; não medi por função:** [leitura]
- inversa recalculada a cada triângulo testado, mesmo com transform identidade, e a cada grupo: `src/object.rs:31`, `src/groups.rs:88`;
- cópia do objeto inteiro em cada acerto: `Object` tem 688 bytes e `Intersection`, 696 (tamanhos [verificado]): `src/intersection.rs:66-69`, `src/triangle.rs:66`;
- lista e ordenação em cada nível da árvore, e de novo no mundo: `src/groups.rs:93-100`, `src/world.rs:42`;
- raio de sombra que calcula todos os acertos, sem parar no primeiro: `src/world.rs:99`;
- trava única da tela: `src/camera.rs:103`.

**Pode quebrar:**
- Trocar a ordem das contas muda o arredondamento; `cap9` e `cap8` já mostram diferenças de 1 nível. [leitura] seção 4
- A ordenação não preserva a ordem de empates; mexer nela pode trocar qual objeto ganha. [leitura] `src/intersection.rs:115`
- Identificar o triângulo por número, e não pelo conteúdo, pode alterar n1/n2 (R2) e a imagem. [previsão] `src/intersection.rs:80-93`
- Os contadores `count!()` do Librarian ficam nas funções quentes. [verificado] `src/object.rs:30`, `src/triangle.rs:39`, `src/bounds.rs:60`, `src/matrix.rs:194`, `src/world.rs:46`
- Nenhum teste cobre `Triangle::smooth`, `load_bvh_smooth` nem mundo com grupos. [verificado] Busca de texto em `src/` e `tests/`; `src/obj.rs:180-210` só testa a malha simples.

### Passo 3: sombra do vidro
**Toca:** `is_shadowed` devolve sim ou não, `shade_hit` repassa e `lighting` recebe esse sim ou não. [verificado] `src/world.rs:92`, `src/world.rs:49-50`, `src/materials.rs:43`, `src/materials.rs:60`

**Pode quebrar:**
- Mudam as cenas com material transparente: `cap11`, `cap12`, `cap13`, `cap15` e `cena_video`, além das duas do Librarian. [previsão] `caps/cap11.rs:30`, `caps/cap12.rs:53`, `caps/cap13.rs:116`, `caps/cap15.rs:52`, `src/bin/cena_video.rs:53`, `src/bin/librarian_measure.rs:39`, `src/bin/librarian_measure_mesh.rs:32`
- O próprio vidro pode mudar de aparência, porque hoje faz sombra em si mesmo. [previsão] `src/world.rs:49`
- Pode mudar o hash do teste com chão transparente. [previsão] `src/camera.rs:334`, `src/camera.rs:354`
- Num sólido em malha, entrada e saída são dois triângulos, logo dois acertos por sólido (sonda de R2 [verificado]). `src/triangle.rs:65-67`

O tipo de sombra fica **em aberto**, para o passo 3.

### Passo 4: capítulo 16, CSG
**Toca:** o tipo `Object`, a interseção, as caixas e a normal; não há CSG hoje. [verificado] `src/object.rs:44-52`, `README.md:23`

**Pode quebrar:**
- `Object` é copiável (`Copy`); uma forma que contém outras, guardadas em `Box`, não pode ser. Isso alcança todo código que copia objeto. [leitura] `src/object.rs:44`, `src/triangle.rs:66`, `src/intersection.rs:65`
- `Groups` não é um `Object`, então um grupo ou uma malha não pode ser filho de CSG sem mudança. [verificado] `src/groups.rs:11-16`, `src/object.rs:45-52`
- O CSG precisa saber de qual filho veio cada acerto; a igualdade atual confunde dois filhos idênticos. [leitura] `src/intersection.rs:88-89`
- As tampas de cilindro e cone entram na lista depois da ordenação; o CSG depende da ordem. [verificado] a inserção, `src/cylinder.rs:95-98`, `src/cone.rs:100-102`
- R5 e R6 aparecem quando houver formas dentro de formas. [previsão] `src/object.rs:35-41`, `src/object.rs:170-173`

### Passo 5: página web com three.js
**Toca:** falta a página, o formato de troca da cena e a ponte até o render. Existe um rascunho, `SceneSpec`, só usado nos próprios testes. [verificado] `src/scene.rs:78-82`, `src/scene.rs:145-167` (busca de texto; não há reflexão nem macro que o use)

**Pode quebrar:**
- O `SceneSpec` não tem posição da câmera, reflexo, transparência, índice de refração, brilho, padrão nem malha; o tipo da forma é texto livre, e o transform não é validado. [verificado] `src/scene.rs:5-9`, `src/scene.rs:42-63`
- R1 faz a imagem não bater com a prévia do three.js, e pode derrubar o render quando a pessoa girar a câmera. [previsão] `src/transformations.rs:18`
- Cena inválida vira quebra do programa, não mensagem de erro. [verificado] `src/matrix.rs:196`, `src/obj.rs:21-28`, `src/obj.rs:115`
- As cores podem diferir da prévia: o PNG sai sem correção de gama. [previsão] `src/canvas.rs:98-100`
- O render usa threads (`rayon`) e as malhas são lidas do disco; o efeito disso depende da opção em aberto. [verificado] `src/camera.rs:99`, `src/obj.rs:159`

Servidor local ou WebAssembly fica **em aberto**, para o passo 5.

## 6. Classificação das peças

"Fica" quer dizer sem mudança prevista nos cinco passos. Na dúvida, a peça fica congelada: sem uso novo e sem melhora.

| Peça | Classe | Onde muda, ou por quê |
|---|---|---|
| `src/tuple.rs`, `color.rs`, `ray.rs`, `lights.rs`, `patterns.rs`, `plane.rs`, `equivalent.rs` | fica | base do livro |
| `src/canvas.rs` | fica | saída PNG e PPM |
| `src/sphere.rs`, `cube.rs`, `cylinder.rs`, `cone.rs` | muda | passos 2 e 4 (acertos); defeitos menores esperam decisão |
| `src/triangle.rs`, `obj.rs`, `groups.rs`, `bounds.rs` | muda | passos 2 e 4 |
| `src/matrix.rs` | muda | passo 2 (inversa) |
| `src/camera.rs` | muda | passo 2 (laço do render) |
| `src/intersection.rs`, `object.rs` | muda | passos 2 e 4 |
| `src/world.rs` | muda | passos 2 e 3 |
| `src/materials.rs` | muda | passo 3 (sombra) |
| `src/transformations.rs` | muda, se você decidir corrigir R1 | sem passo definido |
| `src/scene.rs` | congelada | sem uso; decidir no passo 5 |
| `src/bin/cena_video.rs` | fica | ponto de entrada; candidata a referência |
| `src/bin/bench_render.rs`, `bench_external_render.rs` | fica | medem tempo de cenas pequenas |
| `caps/*.rs` | fica | cenas do livro; `cap6` e `cap7` esperam decisão (seção 4) |
| Imagens com programa que as grava | fica | 6 iguais, 5 diferentes |
| Imagens sem programa que as grave | congelada | histórico; duas estão no topo do README |
| `*.obj` | fica | dado original |
| `tests/equivalence_boundary.rs`, `Cargo.toml`, `Cargo.lock` | fica | |
| `.gitattributes` | muda | passo 1 |
| `.idea/`, `renderer.iml` | congelada | configuração do editor |
| `ai/`, `librarian.json`, `src/bin/librarian_measure*.rs`, `src/count.rs`, `count!()` | congelada | do Librarian; não mudar |
| CI, comparador, referências, portão | falta | passo 1 |
| Teste de malha suave e de grupos no mundo | falta | antes do passo 2 |
| CSG | falta | passo 4 |
| Formato de cena completo, página e ponte | falta | passo 5 |

**Sai:** nada proposto.

## 7. Limites

- Só Windows e uma máquina. Nada foi medido no Linux.
- Não medi tempo por função: a lista do passo 2 vem de leitura.
- Não abri as imagens para julgar a aparência; comparei pixels.
- Não procurei em que commit cada imagem deixou de bater com o código.
- Não houve revisão separada: o Enki a pede para mudança de código, e aqui não houve.

## 8. Frase do objetivo, a confirmar

> Evoluir este ray tracer em Rust, feito com o livro The Ray Tracer Challenge.

**O que o projeto não faz** (proposta minha, tirada do seu pedido; só vale se você confirmar):
- não muda nem usa como processo o que é do Librarian;
- não troca a imagem para ganhar velocidade: no passo 2 ela fica idêntica.

Falta você dizer se há algo mais, por exemplo sobre o alcance do produto.

## 9. O que você valida

| Abra | O que deve aparecer | O que significa se bater |
|---|---|---|
| `src/transformations.rs:16-18` | `true_up` com x, y, z; `forward` com x, **x**, z | R1 é real |
| `src/world.rs:101-105` | `return true` sem olhar o material | R3 é real |
| `src/intersection.rs:88` | comparação do objeto inteiro | base de R2 |
| `caps/cap7.rs:72` | grava `cap8.ppm` | o programa do 7 sobrescreve a imagem do 8 |
| Seção 6 | a classe de cada peça | você concorda com o que fica, muda e congela |
