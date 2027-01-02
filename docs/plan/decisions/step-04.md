# Decisões do passo 4

O estudo está no [relatório da parada 1](../../reports/documentation-04/stop-1.md). As opções são citadas pela seção 11 dele.

## D-55
**A sombra do vidro é a opção 5: transparência, cor e borda (a pessoa, 2027-01-02; a borda é ideia do agente, e a opção, recomendação dele).**
- **Por quê (da pessoa):** a 5 é a única que mostra, em todas as cenas, que o objeto é vidro e de que cor ele é.
- **A regra:** cada superfície de vidro entre o ponto e a luz multiplica a luz por transparência x cor x (1 - borda). Objeto opaco zera.
- **Recusadas:** nenhuma sombra; só transparência; transparência e cor; transparência e borda.
- **Onde entra:** spec do passo 4: P2. Termina a ressalva da D-36.

## D-56
**A parede de dentro do vidro fica como hoje (a pessoa, 2027-01-02; recomendação do agente).**
- **Por quê:** acesa, a bola da `cap11` e a da `librarian_measure` estouram em branco.
- **Condição (da pessoa):** exatamente como hoje, também com a lâmpada dentro do vidro. O que depende da R5 vira pergunta obrigatória da spec do passo 5.
- **Recusada:** acender a parede de dentro.
- **Onde entra:** spec do passo 4: P2, caso 12.

## D-57
**Na malha, quem diz se o raio entra ou sai é o lado da face (a pessoa, 2027-01-02; recomendação do agente).**
- **Por quê:** as nossas malhas têm buracos, e contar faces errava o lado em 8,8% dos raios que chegam ao vidro na `cap15` e em 6,7% na `cena_video`.
- **Condição:** o `.obj` precisa ter as faces em ordem.
- **Recusada:** contar faces, par ou ímpar.
- **Onde entra:** spec do passo 4: P1.

## D-58
**Nos dois testes do livro, muda só o valor do vermelho (a pessoa, 2027-01-02; recomendação do agente).**
- **Condições (da pessoa):** a conta do valor novo é feita à parte, e não tirada do programa. O valor do livro fica no comentário.
- **Recusada:** um campo por objeto só para manter os valores do livro.
- **Onde entra:** spec do passo 4: P2, "Os dois testes do livro".

## D-59
**`t` NaN depois de um vidro quebra, com a mensagem (a pessoa, 2027-01-02; recomendação do agente). Restringe a D-34 e a D-48 a objeto opaco.**
- **Por quê:** o vidro não tapa a luz toda, e o NaN depois dele muda a resposta. Ignorar seria erro calado.
- **Recusada:** ignorar o NaN.
- **Onde entra:** spec do passo 4: P2, caso 13.

## D-60
**A R2 entra antes da R3, cada uma no seu commit (a pessoa, 2027-01-02; recomendação do agente).**
- **Por quê:** a parede de dentro já nasce com a regra certa nas malhas.
- **Condição (da pessoa):** as referências são trocadas uma vez só, depois das duas, e a pessoa olha cada cena que mudou antes de aprovar.
- **Recusada:** a R3 primeiro.
- **Onde entra:** spec do passo 4: "Paradas".

## D-61
**Ganham teste os seis erros novos da sombra, o `t > 1e-7` e as duas folgas da caixa; os outros cinco da D-54 ficam como limite escrito (a pessoa, 2027-01-02; recomendação do agente).**
- **Por quê:** nos outros cinco não há caso conhecido em que o vidro mude a resposta.
- **Recusadas:** teste para todos; teste só para os novos.
- **Onde entra:** spec do passo 4: "Casos perigosos e testes", junto do commit da R3.

## D-62
**Malha de vidro com faces ao contrário avisa ao carregar; malha espelhada pelos vértices é corrigida (a pessoa, 2027-01-02, ao validar a spec; proposta e recomendação do agente).**
- **Por quê:** a regra da D-57 depende da ordem das faces, e o erro seria calado. As duas coisas são feitas uma vez, ao carregar, sem custo por raio.
- **Recusada:** recusar o arquivo. As nossas malhas têm buracos, e neles a conferência é indício, e não prova.
- **Onde entra:** spec do passo 4: P1, "A conferência das faces", casos 16 a 18.

## D-63
**Vidro com número inválido quebra com mensagem, visto ou no caminho da luz (a pessoa, 2027-01-02, ao validar a spec; proposta e recomendação do agente).**
- **O que é inválido:** índice de refração infinito, NaN, zero ou negativo; cor NaN, também a do desenho; transparência infinita, NaN ou negativa.
- **Por quê:** hoje dá cor NaN ou uma cor qualquer, calada.
- **Recusada:** só escrever o limite.
- **Onde entra:** spec do passo 4: P2, caso 14.

## D-64
**O `count!()` de `is_shadowed` muda para a função que o render passa a chamar (a pessoa, 2027-01-02, ao validar a spec; proposta e recomendação do agente).**
- **Condição:** a da D-30: conta a mesma coisa, do mesmo jeito.
- **Recusada:** não mover. A contagem da sombra cairia a zero.
- **Onde entra:** spec do passo 4: P2, contagem da malha.

## D-65
**O caminho antigo, `Intersection::prepare_computations`, recusa malha de vidro com mensagem (a pessoa, 2027-01-02, ao validar a spec; proposta e recomendação do agente).**
- **Por quê:** ele não sabe de que malha veio cada triângulo, e responderia errado, calado. Só os testes o usam.
- **Recusada:** só documentar.
- **Onde entra:** spec do passo 4: P1, caso 4.

## D-66
**A piora de tempo que faz parar é mais de 5% na `cena_video` ou de 10% na `librarian_measure`, contra hoje (a pessoa, 2027-01-02, ao validar a spec; proposta e recomendação do agente).**
- **Recusada:** não ter limite.
- **Onde entra:** spec do passo 4: "Como medir o tempo", P3.

## D-67
**O Linux é conferido antes de aprovar as imagens, num ramo temporário do GitHub (a pessoa, 2027-01-02, ao validar a spec).**
- **Por quê (da pessoa):** se o Linux der outro pixel, quer saber antes de aprovar as imagens.
- **Como:** depois do commit da P2 e antes do "pode gravar" da P3, o código vai para um ramo temporário, só para o CI rodar.
- **Condições (da pessoa):** `testes` e `sistemas` verdes; os jobs `regua` ficam vermelhos, porque as referências são as antigas, e só as 5 cenas previstas podem mudar. O push e a exclusão do ramo pedem autorização, cada um na sua hora.
- **Onde entra:** spec do passo 4: P3, "Linux".
