# Decisões

Índice. O texto de cada uma fica em `decisions/step-NN.md`. Decisão registrada não se edita: a nova cita a antiga.

| N | Decisão (uma linha) | Data | Estado | Texto |
|---|---|---|---|---|
| D-1 | O erro da câmera (R1) é um passo próprio, logo depois do portão | 2026-12-29 | vale | [step-00](decisions/step-00.md#d-1) |
| D-2 | A ordem dos seis passos | 2026-12-29 | vale | [step-00](decisions/step-00.md#d-2) |
| D-3 | Os outros defeitos ficam "para acompanhar", cada um ligado a um passo | 2026-12-29 | vale | [step-00](decisions/step-00.md#d-3) |
| D-4 | O objetivo e o que o projeto não faz | 2026-12-29 | vale | [step-00](decisions/step-00.md#d-4) |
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
| D-26 | Câmera olhando na direção do `up`: aceita no passo 2; o passo 6 não fecha sem resolver, do jeito que a pessoa decidir; até lá, nenhuma cena nova da régua olha assim | 2026-12-31 | vale | [step-02](decisions/step-02.md#d-26) |

O próximo número livre está em [inbox.md](inbox.md).
