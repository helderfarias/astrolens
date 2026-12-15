# AstroLens 1.0.1 • Guia rápido

## Abra sua primeira sessão

Comece com uma pasta de exposições do mesmo alvo, feitas com a mesma câmera e o mesmo filtro. O objetivo é separar as melhores para o empilhamento.

![Sessão da NGC 1316 no AstroLens](imagens/sessao.png)

1. **Inicie o AstroLens.** No Windows, extraia o ZIP e abra AstroLens.exe. No macOS, abra AstroLens.app. Clique em **Pasta** ou arraste a pasta para a janela. Para começar por uma foto específica, clique em **Arquivo**.

2. **Escolha uma exposição.** Clique na miniatura à esquerda. Use as setas para cima e para baixo para mudar de imagem. **Reproduzir** mostra a sequência. Clique em **Pausar** para examinar um quadro.

3. **Amplie uma estrela.** Aponte para ela e use a roda do mouse ou o trackpad. Arraste a imagem para deslocá-la. Use **1:1** para ver os pixels e **Ajustar** para voltar à imagem inteira.

4. **Acerte a prévia.** No painel direito, clique em **Auto**. Ajuste **Brilho** e **Stretch** abaixo da imagem para revelar detalhes. Esses ajustes afetam apenas a visualização.

> **A imagem está cinza?** Confira **Cor · Debayer** na aba **Visão**. A opção fica disponível quando o AstroLens reconhece o padrão de cores Bayer no cabeçalho FITS.

## Encontre imagens para revisar

O FWHM indica a largura aparente das estrelas. Em condições semelhantes, valores menores costumam indicar estrelas mais nítidas. Use a medida para escolher o que examinar de perto.

![Tabela de medições ordenada pelo FWHM](imagens/medicoes.png)

1. **Aguarde a análise.** Quando a contagem em **Sessão** terminar, selecione **FWHM** no gráfico inferior. A linha tracejada mostra o limite. As barras laranja indicam valores acima dele. A seleção atual aparece em turquesa.

2. **Veja os maiores valores.** Clique em **Medições** e depois em **Maior primeiro**. Clique em uma linha para abrir a exposição. Essa ação limpa os filtros da galeria.

3. **Revise os casos suspeitos.** No segundo filtro à esquerda, escolha **Acima do limite**. Compare estrelas em **1:1**. Procure estrelas alongadas, foco ruim ou rastros. A faixa rosa indica **Possível rastro**, mesmo com FWHM baixo. Confira também **Sem medição**, que pode indicar poucas estrelas, escala ausente ou erro de leitura.

4. **Ajuste o limite se necessário.** Clique em **Limite**. Use a escala do FITS ou escolha pixels. Para manter o cálculo automático, deixe o máximo vazio. Com menos de cinco medições válidas, informe um máximo manual.

> **Exemplo de escala.** Com pixel de 4,63 µm e distância focal de 1218 mm, a escala é (4,63 ÷ 1218) × 206,265 = 0,7841″/px. Uma estrela com FWHM de 4,25 px mede cerca de 3,33″. O limite varia por sessão.

## Classifique as exposições

Cada imagem recebe uma única classificação. Você pode usar os botões abaixo das miniaturas ou as letras do teclado. As escolhas ficam salvas localmente ao reabrir a mesma pasta.

![Confirmação da aprovação em lote](imagens/aprovar.png)

1. **Comece pelas imagens neutras.** Se preferir revisar uma por vez, use **A** para aprovar, **R** para rejeitar, **F** para marcar como favorita e **U** para voltar ao estado neutro. Rejeitar mantém o arquivo original.

2. **Para aprovar em lote**, selecione **Dentro do limite** no segundo filtro e confira as imagens. Clique em **Aprovar todas…**. Se aparecer a escolha de alcance, use **Somente o filtro atual** para preservar o restante da sessão.

3. **Confira antes de confirmar.** Leia quantas imagens vão mudar, incluindo as rejeitadas e favoritas. Após a análise, possíveis rastros ficam de fora por padrão. Clique em **Aprovar**. Para aprovar a pasta inteira, escolha **Sessão inteira**.

4. **Revise o resultado.** Volte a **Qualquer FWHM** e escolha **Aprovadas** no primeiro filtro. Use as setas para conferir a seleção. Se encontrar uma imagem ruim, pressione **R**. Ela sairá da lista de aprovadas.

> **Atenção ao filtro vazio.** Se nenhuma imagem atender aos filtros, a aprovação em lote oferece apenas a sessão inteira. Cancele e confira os filtros. Para ver tudo, escolha **Todas** e **Qualquer FWHM**.

## Exporte os arquivos selecionados

O AstroLens copia os FITS originais para a pasta escolhida. Os arquivos mantêm os dados de captura, sem os ajustes de brilho, cor ou stretch da prévia.

![Escolha das categorias para exportação](imagens/exportar.png)

1. **Clique em Exportar…** no canto inferior esquerdo. A janela mostra o total de cada categoria na sessão inteira, mesmo que a galeria esteja filtrada.

2. **Marque as categorias.** Para levar as imagens boas ao empilhamento, escolha **Aprovadas** e, se desejar, **Favoritas**. Uma favorita é uma categoria separada. No exemplo acima, selecionar as duas categorias reúne 10 imagens.

3. **Selecione o destino.** Clique em **Escolher pasta** e selecione uma pasta vazia, como NGC1316/selecionadas. Acompanhe o progresso. Se cancelar, as cópias já concluídas permanecem no destino.

4. **Confira o resumo.** Verifique os totais de arquivos copiados, já existentes e com falha. Nomes existentes são ignorados. Se houver falhas, confira o espaço livre e a permissão de escrita antes de repetir a operação.

> **Próximo passo.** Abra a pasta de destino e confira as imagens. Se usar o PixInsight, adicione essas exposições como Light frames no WBPP. Guarde a pasta original para poder refazer a seleção.
