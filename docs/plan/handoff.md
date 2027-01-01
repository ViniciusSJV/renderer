# Passagem de sessão

**Atualizada em:** 2027-01-01. Só o estado atual; ao atualizar, substitua.

- **Passo e parada:** passo 3, com a P3 e a P4 validadas em 2027-01-01. A próxima é a P5a, sozinha, que não começou e pede sessão nova.
- **Pronto, sem commit:** nada.
- **Commitado:** P3, `93ac518`; P4, `19171f3`; e um commit com os três testes da D-43, no topo do ramo `enki`. O push dos três foi pedido pela pessoa em 2027-01-01.
- **Esperando a pessoa:** a autorização da P5a.
- **A trava** pergunta antes do commit e do push. Ela recusa também `git checkout .`, até numa cópia: restaure copiando os arquivos.
- **Na caixa:** nada; próximo número livre, D-44.
- **Para a P5a:**
  - confira antes: ramo `enki`, árvore limpa, e o CI do topo verde com `ci-green.js`. Só o topo do push tem CI;
  - só as seis formas e `src/object.rs`. Nada muda em `world.rs` nem em `groups.rs`, e o render ainda não usa `each_t`;
  - ensaio: `docs/reports/documentation-03/prototype/p5a.diff`. Ele não tem os comentários com a origem;
  - `local_intersect` devolve a mesma lista, na mesma ordem. O plano entrega o NaN: `!(... < EPSILON)`. Cone e cilindro fechados: as tampas entram depois de a lateral ser ordenada, e só quando a conta da lateral chega ao fim;
  - comparar `local_intersect` com `local_same.rs` é obrigatório: o hash da P5a tem de ser o da P4. Os testes não bastam: o R4 da P1, tampas testadas fora de hora, só cai ali;
  - 241 testes; portão sem previsão, 12 `identica`; contagem igual à da P4, com o contador do triângulo mudando de lugar (D-30);
  - replantar o R4 e os que tocam as formas; as trocas estão no [relatório da P1](../reports/step-03/stop-1.md), seções 5, 8 e 9;
  - atenção do revisor: cone e cilindro fechados, ordem da lista, tampas e raio paralelo;
  - tempo, em rodízio: P4, P4 repetida e P5a, com "PAUSE A GRAVAÇÃO" e "PODE GRAVAR". Não precisa trazer ganho; não pode piorar mais de 3% em nenhuma cena. A `librarian_measure` varia: a regra para repetir o bloco está na spec, em "Como medir o tempo".
- **Ao plantar erros em cópias:** rode antes a cópia sem erro. Copiar arquivos no Windows mantém a data, e o cargo pode reaproveitar o programa anterior.
- **Para as paradas seguintes:**
  - as atenções do revisor de cada uma estão na spec, em "Paradas" (D-37). Na P6 entrou o NaN contado como "atrás" (D-42);
  - a conta da inversa é "exatamente assim": outra ordem muda o `cap12`. O caso 18 compara com uma cópia congelada; se falhar, é parada, e não motivo para mudar o teste.
- **Em qualquer parada:**
  - o portão roda sem previsão: qualquer `diferente` reprova;
  - nenhuma cena nova da régua pode olhar na direção do `up`: limite conhecido, sem passo (D-26, D-38);
  - antes do push, varrer caminho de máquina, e-mail em arquivo, chave, token e dado de pessoa; link de página pública citada como fonte não para o push (a pessoa, 2026-12-31);
  - os programas de `caps/` sobrescrevem imagens versionadas: rodar de uma pasta fora do repositório.
- **Sem investigar:** o GitHub avisou de 1 vulnerabilidade alta no ramo padrão (alerta 1 do Dependabot).
- **Pode afirmar:** nesta máquina, no Windows, a `cena_video` em 1920x1080 caiu de 7562 para 1699 ms com a P3 e a P4, com as 12 imagens idênticas. Em cópias, as sete mudanças juntas dão de 9 a 12 vezes. **Não pode afirmar:** o mesmo no Linux.
