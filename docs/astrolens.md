# AstroLens · Visualização FITS

O AstroLens abre os arquivos locais em modo de leitura. As classificações e o cache são independentes dos originais. Veja o [guia rápido](tutorial.md) para os comandos e atalhos.

## Comportamento

- Abrir uma pasta busca FITS recursivamente em segundo plano e inicia a análise sem selecionar a primeira exposição. Abrir um arquivo carrega a exposição e identifica as demais na mesma pasta.
- As extensões aceitas na galeria são FIT, FITS e FTS, em qualquer combinação de maiúsculas e minúsculas.
- A leitura seleciona a primeira imagem 2D compatível. O cabeçalho e a amostra física pertencem à exposição selecionada.
- As coordenadas começam em (1, 1) no canto inferior esquerdo. A prévia não aplica correção de orientação celeste.
- Trocar de exposição preserva o enquadramento quando as dimensões coincidem. Uma mudança de dimensões reenquadra a imagem.
- A triagem é manual. FWHM e possíveis rastros orientam a revisão. O filtro da galeria não restringe as categorias de exportação.

## Limites

- CFITSIO em modo de leitura, primeira imagem 2D, amostras físicas em f64 e origem FITS embaixo à esquerda. A prévia aceita até 48 milhões de pixels e 16384 por eixo. Pixels BLANK ficam fora das estatísticas.
- A CPU calcula percentis, histograma amostrado, interpolação Bayer e contraste em paralelo com Rayon. A GPU apresenta a textura e aplica zoom e deslocamento. Ao reduzir imagens grandes em pelo menos 2×, a prévia usa blocos de 2 × 2 pixels. Ao ampliar, o aplicativo volta à resolução original. A leitura do cursor sempre usa a amostra original.
- Os ZIPs de release para macOS ARM64 e Windows x64 incluem a CFITSIO. Para compilar localmente, consulte o README.

## Planejar integração

Abra uma exposição individual linear em ADU e selecione **Qualidade → Planejar integração · SNR**. Confira o alvo (mediana central de até 21 × 21 pixels) e o céu (mediana amostrada do quadro). Para um alvo fora do centro ou um campo muito preenchido, substitua as medidas por valores representativos. Clique em cada campo, digite o valor e confirme com Enter. Fechar ou Esc descarta a simulação.

A duração vem de EXPTIME ou EXPOSURE. Informe o ganho em e⁻/ADU se faltar EGAIN. GAIN pode ser apenas o ajuste da câmera. A contagem começa em uma exposição e a meta em SNR 30. Ajuste a contagem para incluir apenas exposições equivalentes do mesmo filtro.

O sinal por pixel em elétrons é a diferença entre alvo com céu e fundo, multiplicada pelo ganho. No modo medido, o desvio do fundo é 1,4826 × MAD convertido para elétrons. No modo de câmera, a variância de fundo é (céu − bias) × ganho mais o quadrado do ruído de leitura (RDNOISE ou READNOIS). O fundo bruto já contém a contribuição térmica. Informe o nível de bias medido em ADU.

O SNR individual é o sinal dividido pela raiz da soma do sinal com a variância de fundo. O gráfico projeta esse SNR multiplicado pela raiz da contagem de exposições independentes. O tempo exclui intervalos. Gradientes, ruído correlacionado e mosaicos Bayer podem afetar a previsão. O cálculo combina as amostras do sensor e não separa canais. A métrica estelar da triagem permanece independente.

## Analisar a sessão

Com uma pasta aberta, clique em **Analisar** ao lado de **Sessão**. O aplicativo lê todos os FITS da sessão em segundo plano, inclusive os ocultos e rejeitados. Fechar ou Esc interrompe a análise após a leitura em andamento. Reabra a pasta para incluir arquivos adicionados depois da abertura.

O relatório exclui calibrações identificadas por DARK, BIAS, FLAT ou ZERO em IMAGETYP ou FRAME. Agrupa por alvo, filtro, câmera, dimensões, padrão Bayer, binning, ganho e unidade. Confira os grupos com dados ausentes. Os tempos podem variar dentro da série. A FWHM usa apenas medições positivas. As classificações permanecem inalteradas.

O SNR projetado corresponde à soma dos sinais centrais acima do fundo dividida pela raiz da soma das variâncias. Flutuações negativas também entram na soma. Sem EGAIN, só o ruído de fundo entra na variância e a projeção pode ser otimista. O tempo adicional supõe a mesma distribuição de exposições e condições. A meta inicial é 30 e pode ser alterada com Enter sem reler os arquivos. Não há registro ou empilhamento de pixels. Use imagens lineares em ADU com o alvo no centro.
