# Decisões

Índice. O texto de cada uma fica em `decisions/step-NN.md`. Decisão registrada não se edita: a nova cita a antiga.

| N | Decisão (uma linha) | Data | Estado | Texto |
|---|---|---|---|---|
| D-1 | O erro da câmera (R1) é um passo próprio, logo depois do portão | 2026-12-29 | vale | [step-00](decisions/step-00.md#d-1) |
| D-2 | A ordem dos seis passos | 2026-12-29 | vale; o passo 6 saiu com a D-38 | [step-00](decisions/step-00.md#d-2) |
| D-3 | Os outros defeitos ficam "para acompanhar", cada um ligado a um passo | 2026-12-29 | vale | [step-00](decisions/step-00.md#d-3) |
| D-4 | O objetivo e o que o projeto não faz | 2026-12-29 | vale; a página saiu com a D-38 | [step-00](decisions/step-00.md#d-4) |
| D-5 | Prefixo `D-`; commits em português, sem acentos e sem coautoria | 2026-12-29 | vale | [step-00](decisions/step-00.md#d-5) |
| D-6 | O que é erro grave, e o que entra em `serious` no portão | 2026-12-29 | vale | [step-00](decisions/step-00.md#d-6) |
| D-7 | A régua compara pixels, com tolerância zero | 2026-12-29 | vale | [step-00](decisions/step-00.md#d-7) |
| D-8 | CI em Linux e Windows, com o Rust fixo em 1.98.1 | 2026-12-29 | vale | [step-00](decisions/step-00.md#d-8) |
| D-9 | O vocabulário do projeto | 2026-12-29 | vale | [step-00](decisions/step-00.md#d-9) |
| D-10 | Fim de linha LF por padrão, acima das regras do Librarian | 2026-12-29 | vale | [step-00](decisions/step-00.md#d-10) |
| D-11 | Comentários no código em português sem acentos, com passo e decisão | 2026-12-29 | vale | [step-00](decisions/step-00.md#d-11) |
| D-12 | A régua tem 12 cenas, com `cena_video` em 480x270; cena nova entra quando um passo criar algo que nenhuma cobre | 2026-12-29 | vale | [step-01](decisions/step-01.md#d-12) |
| D-13 | `cap6` e o teste do fim de linha do PPM corrigidos antes das referências; exceção à D-7 | 2026-12-29 | vale | [step-01](decisions/step-01.md#d-13) |
| D-14 | Como a referência é trocada, com commit próprio e conferência no CI; entrada na `master` sem squash | 2026-12-29 | vale | [step-01](decisions/step-01.md#d-14) |
| D-15 | Aviso de cor inválida; amplia a D-6: cor infinita também é erro grave | 2026-12-29 | vale | [step-01](decisions/step-01.md#d-15) |
| D-16 | Rust fixo no arquivo do CI, e o medidor recusa outra versão; completa a D-8 | 2026-12-29 | vale | [step-01](decisions/step-01.md#d-16) |
| D-17 | Um push antes de gravar as referências, para comparar os sistemas | 2026-12-29 | vale | [step-01](decisions/step-01.md#d-17) |
| D-18 | O `--accept` recusa cena sem referência que já está na linha de base; completa a D-14 | 2026-12-29 | vale | [step-01](decisions/step-01.md#d-18) |
| D-19 | O passo 2 corrige o R1 e o zoom da câmera, em dois commits de código; referências trocadas uma vez só | 2026-12-30 | vale | [step-02](decisions/step-02.md#d-19) |
| D-20 | A câmera se afasta do livro: eixos lateral e vertical com comprimento 1 | 2026-12-30 | vale | [step-02](decisions/step-02.md#d-20) |
| D-21 | Os dois testes de hash ficam; valor trocado nos dois commits, com origem de fora do código | 2026-12-30 | vale | [step-02](decisions/step-02.md#d-21) |
| D-22 | Imagens da raiz regravadas uma vez, depois do passo 5 e antes do pull request para a `master` | 2026-12-30 | vale | [step-02](decisions/step-02.md#d-22) |
| D-23 | O Librarian não é atualizado no passo 2; o passo 3 só começa com medida nova | 2026-12-30 | vale | [step-02](decisions/step-02.md#d-23) |
| D-24 | A P2 ganha um teste: numa câmera girada e inclinada, o raio do centro passa pelo alvo; 221 testes | 2026-12-30 | vale | [step-02](decisions/step-02.md#d-24) |
| D-25 | O teste da D-24 confere também a distância do alvo, porque o raio do centro sozinho não acusa o olhar estragado; completa a D-24 | 2026-12-31 | vale | [step-02](decisions/step-02.md#d-25) |
| D-26 | Câmera olhando na direção do `up`: aceita no passo 2; o passo 6 não fecha sem resolver, do jeito que a pessoa decidir; até lá, nenhuma cena nova da régua olha assim | 2026-12-31 | vale; sem passo que resolva, pela D-38 | [step-02](decisions/step-02.md#d-26) |
| D-27 | O passo 3 faz sete mudanças de velocidade, uma por commit, com os erros plantados pegos antes; sem parar no acerto mais perto | 2026-12-31 | vale | [step-03](decisions/step-03.md#d-27) |
| D-28 | A compilação com LTO entra por último; o fechamento mostra o tempo com e sem ela | 2026-12-31 | vale | [step-03](decisions/step-03.md#d-28) |
| D-29 | O que é ganho: 5 rodadas em rodízio, mediana de 3% ou mais, mais rápido em todas; nenhuma cena piora mais de 3% | 2026-12-31 | vale | [step-03](decisions/step-03.md#d-29) |
| D-30 | Autorizado mover dois `count!()` (eram um, até a validação da spec) e pôr outros; o antes e o depois contam a mesma coisa | 2026-12-31 | vale | [step-03](decisions/step-03.md#d-30) |
| D-31 | Transform mudado depois de `World::new` e `t` NaN continuam "para acompanhar" | 2026-12-31 | vale; a exceção sobre a sombra foi relaxada pela D-34 | [step-03](decisions/step-03.md#d-31) |
| D-32 | O `t` NaN seria conferido na montagem do mundo | 2026-12-31 | substituída pela D-34 | [step-03](decisions/step-03.md#d-32) |
| D-33 | As inversas que sobram ficam de fora | 2026-12-31 | vale | [step-03](decisions/step-03.md#d-33) |
| D-34 | A sombra para no primeiro acerto válido e só reage ao `t` NaN que aparecer antes dele | 2026-12-31 | vale; restrita a objeto opaco pela D-59 | [step-03](decisions/step-03.md#d-34) |
| D-35 | A P5 do passo 3 em duas paradas: P5a, as formas, sem piorar mais de 3%; P5b, a lista única, com o ganho mínimo da P5 | 2026-12-31 | vale; exceção para a P5a na D-45 | [step-03](decisions/step-03.md#d-35) |
| D-36 | A sombra que para no primeiro acerto supõe objeto opaco; se o vidro deixar passar luz, o passo 4 muda a regra e mede o tempo de novo | 2026-12-31 | vale; a regra nova é a D-55 | [step-03](decisions/step-03.md#d-36) |
| D-37 | A P1 do passo 3 ganha 9 conferências, com 237 testes e 239 da P6 em diante; a inversa é comparada com uma cópia congelada da conta; o que ninguém pega vira atenção do revisor | 2026-12-31 | vale; a contagem mudou com a D-39 | [step-03](decisions/step-03.md#d-37) |
| D-38 | O passo 6, a página web, sai do plano; a câmera que olha na direção do `up` fica como limite conhecido | 2026-12-31 | vale | [step-03](decisions/step-03.md#d-38) |
| D-39 | `Canvas::new` quebra com mensagem clara quando largura x altura estoura; largura e altura 0 no teste dos tamanhos; 238 testes, e 240 da P6 em diante | 2026-12-31 | vale; a contagem mudou com a D-43 | [step-03](decisions/step-03.md#d-39) |
| D-40 | Objeto muito pequeno e cor NaN ou infinita ficam como limite conhecido; a spec do passo 5 confere se o CSG gera pedaços pequenos | 2026-12-31 | vale | [step-03](decisions/step-03.md#d-40) |
| D-41 | P3 e P4 numa rodada só, P7 e P8 em outra; um commit por mudança, um "validado" por grupo | 2026-12-31 | vale | [step-03](decisions/step-03.md#d-41) |
| D-42 | NaN ou infinito no raio pode deixar de quebrar desde a P3: limite aceito, sem mudar código | 2027-01-01 | vale | [step-03](decisions/step-03.md#d-42) |
| D-43 | Três testes a mais antes da P5a: subgrupo, última linha da matriz e conta exatamente 0; 241 testes, e 243 da P6 em diante | 2027-01-01 | vale; a contagem mudou com a D-44 | [step-03](decisions/step-03.md#d-43) |
| D-44 | Na P5a, cada forma reserva na lista só os lugares que usa, numa tentativa só; os testes do `each_t` entram na P5a | 2027-01-01 | vale; os 5% que sobraram, na D-45 | [step-03](decisions/step-03.md#d-44) |
| D-45 | A P5a pode piorar cerca de 5% na `librarian_measure`, só nesta parada; se a P5b não ganhar 48% contra a P4, parar, e a P5a volta para decisão junto | 2027-01-01 | vale; exceção à D-35; a P5b deu 49,3% | [step-03](decisions/step-03.md#d-45) |
| D-46 | Os testes que faltam, A1 a A4, R7, R8 e R9, num commit só deles, antes da P6, em sessão nova | 2027-01-01 | vale; muda a contagem da D-44 | [step-03](decisions/step-03.md#d-46) |
| D-47 | Malha mudada depois de montada pode perder a sombra ou calar um NaN: limite aceito; fechar os campos de `Groups` é pergunta obrigatória do passo 5 | 2027-01-01 | vale | [step-03](decisions/step-03.md#d-47) |
| D-48 | Transform sem inversa não quebra mais no raio de sombra se outro objeto já tapa a luz: terceira exceção | 2027-01-01 | vale; restrita a objeto opaco pela D-59 | [step-03](decisions/step-03.md#d-48) |
| D-49 | Os testes que faltam na sombra, oito erros, num commit só deles, antes da P7 | 2027-01-01 | vale; muda a contagem da D-46 | [step-03](decisions/step-03.md#d-49) |
| D-50 | O teste do limite de 10 compara a malha com o triângulo solto; guarda a resposta de hoje, não a da geometria | 2027-01-01 | vale; exceção à D-49; as duas variantes passam ao passo 4, pela D-54 | [step-03](decisions/step-03.md#d-50) |
| D-51 | O limite perto de zero da inversa ganha teste, num commit só dele, antes da P9 | 2027-01-02 | vale; muda a contagem da D-49 | [step-03](decisions/step-03.md#d-51) |
| D-52 | O portão mais lento por causa da P8 é aceito | 2027-01-02 | vale | [step-03](decisions/step-03.md#d-52) |
| D-53 | O sinal de um NaN pode mudar na inversa, desde a P7: limite aceito | 2027-01-02 | vale; quarta exceção | [step-03](decisions/step-03.md#d-53) |
| D-54 | Os onze erros que ainda passam pelos testes vão para "Para acompanhar": os da sombra no passo 4, os outros no passo 5 | 2027-01-02 | vale; muda o passo das duas variantes da D-50; três dos oito da sombra ganham teste pela D-61 | [step-03](decisions/step-03.md#d-54) |
| D-55 | A sombra do vidro leva transparência, cor e borda (opção 5) | 2027-01-02 | vale | [step-04](decisions/step-04.md#d-55) |
| D-56 | A parede de dentro do vidro fica como hoje, também com a lâmpada dentro | 2027-01-02 | vale | [step-04](decisions/step-04.md#d-56) |
| D-57 | Na malha, entrar ou sair é pelo lado da face, e não por contagem | 2027-01-02 | vale | [step-04](decisions/step-04.md#d-57) |
| D-58 | Nos dois testes do livro muda só o vermelho, com a conta feita à parte | 2027-01-02 | vale | [step-04](decisions/step-04.md#d-58) |
| D-59 | `t` NaN depois de um vidro quebra | 2027-01-02 | vale; restringe a D-34 e a D-48 | [step-04](decisions/step-04.md#d-59) |
| D-60 | A R2 entra antes da R3; as referências são trocadas uma vez só, depois das duas | 2027-01-02 | vale | [step-04](decisions/step-04.md#d-60) |
| D-61 | Nove erros da sombra ganham teste; cinco da D-54 ficam como limite escrito | 2027-01-02 | vale | [step-04](decisions/step-04.md#d-61) |
| D-62 | Malha de vidro com faces ao contrário avisa ao carregar; malha espelhada é corrigida | 2027-01-02 | vale | [step-04](decisions/step-04.md#d-62) |
| D-63 | Vidro com número inválido quebra com mensagem, visto ou na sombra | 2027-01-02 | vale | [step-04](decisions/step-04.md#d-63) |
| D-64 | O `count!()` de `is_shadowed` muda para a função que o render chama | 2027-01-02 | vale; segue a D-30 | [step-04](decisions/step-04.md#d-64) |
| D-65 | O caminho antigo recusa malha de vidro com mensagem | 2027-01-02 | vale | [step-04](decisions/step-04.md#d-65) |
| D-66 | Param o passo 4: mais de 5% de piora na `cena_video` ou de 10% na `librarian_measure` | 2027-01-02 | vale | [step-04](decisions/step-04.md#d-66) |
| D-67 | O Linux é conferido num ramo temporário do GitHub, antes de aprovar as imagens do passo 4 | 2027-01-02 | vale | [step-04](decisions/step-04.md#d-67) |

O próximo número livre está em [inbox.md](inbox.md).
