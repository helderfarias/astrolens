# AstroLens · Guia de uso

[Baixar o guia em PDF](tutorial.pdf) · [Baixar o AstroLens](https://github.com/helderfarias/astrolens/releases/latest)

## 01 · Abra uma sessão

Use o AstroLens para escolher as exposições que vão para o empilhamento. O aplicativo lê os arquivos FITS sem alterar os originais.

![Grade de miniaturas de uma sessão com 34 arquivos](imagens/sessao.png)

### Instale o aplicativo

Baixe o ZIP em [GitHub Releases](https://github.com/helderfarias/astrolens/releases/latest) e extraia todo o conteúdo. No **macOS com Apple Silicon**, use o pacote ARM64 e abra AstroLens.app. No **Windows x64**, mantenha AstroLens.exe e as DLLs na mesma pasta. Os dois pacotes incluem a CFITSIO.

### Escolha a pasta de captura

Clique em **Pasta** ou arraste uma pasta para a janela. O AstroLens busca arquivos .fit, .fits e .fts na raiz e em todas as subpastas, em ordem natural. A galeria mostra os caminhos relativos. A busca ignora links simbólicos, pastas e arquivos identificados como dark ou flat pelo nome ou pelo tipo no cabeçalho FITS. Para inspecionar uma calibração específica, use **Abrir FITS**. A barra superior acompanha a análise. Clique numa miniatura para carregar a exposição completa.

Com **Abrir FITS**, a imagem escolhida abre diretamente e os demais arquivos da pasta entram na sessão. Para voltar à grade e liberar a imagem aberta, clique em **‹ Miniaturas** ou pressione **Esc**.

> Primeiro teste · Abra uma pasta com pelo menos cinco exposições do mesmo alvo. Espere a análise terminar antes de comparar o limite automático.

## 02 · Compare as estrelas

Escolha uma estrela e compare a mesma região em exposições consecutivas. Se as dimensões forem iguais, o AstroLens mantém o enquadramento.

![Janela Níveis com os campos Preto e Branco](imagens/niveis.png)

### Navegue e amplie

Use as setas para cima ou para a esquerda para voltar e para baixo ou para a direita para avançar. **Espaço** inicia ou pausa a reprodução. Também é possível clicar numa miniatura ou numa barra do gráfico.

Gire a roda do mouse sobre a estrela e arraste a imagem para deslocá-la. **1:1** mostra um pixel da imagem por pixel físico da tela. **Ajustar** reenquadra a foto. O rodapé exibe o valor original e as coordenadas FITS, a partir de (1, 1) no canto inferior esquerdo.

### Ajuste a visualização

Em capturas Bayer reconhecidas, **Cor** alterna entre a reconstrução colorida e RAW. **Auto** recupera o contraste automático. **Linear** usa os extremos da imagem. Em **Dados**, ajuste brilho, stretch e as barras de preto e branco sob o histograma.

Abra **Níveis**, clique em **Preto** ou **Branco**, digite o valor e confirme com **Enter**. Mantenha o preto abaixo do branco. Ative **Fixar níveis** para comparar o brilho entre fotos com o mesmo ajuste.

> Se faltar espaço · Use Sessão, Gráfico e Dados para recolher ou exibir os painéis. Em janelas estreitas, os painéis laterais se alternam.

## 03 · Configure o limite de FWHM

O FWHM mede a largura da estrela à metade do brilho de pico acima do fundo. Entre imagens comparáveis, valores menores costumam indicar estrelas mais compactas.

![Janela Limite de FWHM com escala e máximo](imagens/limite.png)

### Escolha a unidade em Limite

**Cabeçalho** usa o tamanho do pixel em micrômetros (XPIXSZ) e a distância focal em milímetros (FOCALLEN). Em **FITS**, use **Pesquisar** para localizar esses campos.

**Escala fixa** permite informar segundos de arco por pixel. Digite o valor e pressione **Enter**. Se os dados ópticos forem desconhecidos, selecione **Pixels** e compare imagens feitas na mesma escala.

### Defina o corte

Com cinco ou mais medidas válidas, o corte automático usa a mediana do FWHM mais 3 × 1,4826 × MAD. MAD é a mediana dos desvios absolutos em relação à mediana. Se for zero, o corte fica em 120% da mediana.

Para usar um corte próprio, digite um valor positivo em **Máximo** na unidade escolhida. Confirme com **Enter**. Para voltar ao automático, apague o conteúdo do campo e pressione **Enter**.

> Exemplo · Escala = 206,265 × tamanho do pixel / distância focal. Com 4,63 µm e 1.224 mm, a escala é 0,780″/px. Uma estrela com FWHM de 5 px mede 3,90″. Com máximo de 3,50″, a imagem fica acima do limite.

## 04 · Identifique possíveis rastros

Uma estrela pode estar alongada mesmo com FWHM baixo. O indicador rosa sinaliza um possível rastro e merece uma conferência em 1:1.

![Medições com uma exposição sinalizada e outras pendentes](imagens/medicoes.png)

### Leia o gráfico e a tabela

Clique no nome da métrica no gráfico para alternar entre FWHM, excentricidade, SNR, estrelas, fundo e ruído. Em **Medições**, escolha a métrica e a ordem. Clique numa linha para abrir a exposição. Essa ação limpa os filtros da galeria.

**Turquesa** identifica a seleção. **Laranja** indica FWHM acima do limite. **Rosa** aponta um possível rastro. Uma linha pendente ainda aguarda análise.

### Revise as suspeitas

Clique em **Qualidade** até chegar a **Possível rastro**. Amplie várias estrelas e compare com a foto anterior. Procure alongamento na mesma direção. Confira também os cantos, pois a análise usa até 1.024 × 1.024 pixels centrais.

Repita com **Acima do limite** e **Sem medição**. Neste último grupo, confira se há estrelas detectáveis e se a escala está disponível. **Dentro do limite** exige uma medida válida, um corte ativo e ausência de alerta de rastro.

> A decisão é sua · O alerta não rejeita o arquivo. Uma exposição neutra ainda não foi classificada. Use Limpar para remover os filtros e rever a sessão inteira.

## 05 · Classifique e exporte

Após revisar cada exposição, marque a categoria desejada. O AstroLens salva as escolhas por pasta, separadas dos arquivos FITS.

![Janela Exportar originais com categorias e escolha de destino](imagens/exportar.png)

### Marque as exposições

**A** aprova, **R** rejeita, **F** marca como favorita e **U** volta a neutra. Cada arquivo ocupa uma única categoria. Clique em **Todas** para percorrer as categorias e combine a seleção com o filtro de qualidade.

Para usar **Aprovar todas…**, aguarde o fim da análise. Escolha **Filtro** para o conjunto visível ou **Sessão** para a pasta inteira. Confira a contagem antes de confirmar. Possíveis rastros ficam de fora por padrão.

A confirmação substitui classificações anteriores nos arquivos incluídos, inclusive rejeitadas e favoritas. Se já marcou rejeições, prefira filtrar as neutras antes de aprovar em lote.

### Copie os originais

Abra **Exportar** e selecione as categorias. Para levar as boas e as favoritas, marque **Aprovadas** e **Favoritas**. Confira a quantidade, clique em **Escolher destino** e selecione a pasta. A exportação mantém as subpastas relativas à raiz. Arquivos existentes são preservados. **Cancelar** mantém as cópias já concluídas.

> Atenção · Exportar considera a sessão inteira, mesmo com a galeria filtrada. Revise os rastros já aprovados. Os ajustes de cor e contraste não são aplicados às cópias.

## 06 · Consulte atalhos e arquivos

Use esta página para retomar uma sessão, localizar as classificações ou consultar as licenças do aplicativo.

### Atalhos do visualizador

- **Cima ou esquerda** — exposição anterior.
- **Baixo ou direita** — próxima exposição.
- **Espaço** — iniciar ou pausar a reprodução.
- **A / R / F / U** — aprovar, rejeitar, favoritar ou voltar a neutra.
- **Enter** — confirmar o campo em edição.
- **Esc** — fechar a janela sobreposta ou voltar da imagem à grade.

As janelas sobrepostas pausam a reprodução e bloqueiam os atalhos da sessão. **Fechar** ou **Esc** mantém as alterações já aplicadas.

### Onde ficam as classificações?

No macOS, consulte **~/Library/Application Support/AstroLens/reviews**. No Windows, abra **%APPDATA%/AstroLens/reviews**. Para guardar as decisões da triagem, faça uma cópia dessa pasta.

### Como renovar as miniaturas?

As miniaturas de até 240 × 144 pixels e as medições ficam em **~/.cache/astrolens/thumbnails/v1/**. O símbolo ~ representa sua pasta de usuário. No Windows, use **%USERPROFILE%/.cache/astrolens/thumbnails/v1/**.

Para recriar o cache, feche o AstroLens, remova apenas a pasta v1 indicada e reabra a sessão. As classificações ficam em outra pasta.

### Versão e licenças

Abra **Sobre** para conferir a versão e a autoria. Na versão da branch main, clique em **Licenças de terceiros** e use os botões laterais do cabeçalho para mudar de página.

> Para quem baixou a v0.1.0 · Os binários originais dessa release ainda não exibem o botão de licenças. Consulte o [arquivo de avisos da v0.1.0](https://github.com/helderfarias/astrolens/releases/download/v0.1.0/THIRD_PARTY_NOTICES.md).
