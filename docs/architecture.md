# Arquitetura desktop

O ponto de entrada configura o Fyne. A janela coordena a sessão e os controles visuais. Os demais pacotes funcionam sem inicializar a interface.

- **internal/ui** monta a janela, o painel e a área de imagem. O estado visual pertence à thread do Fyne.
- **internal/viewer** organiza a lista de arquivos em ordem natural e controla os limites da navegação.
- **internal/fits** valida dimensões e lê o HDU selecionado com astrogo/fitsio. Frame conserva os bytes originais. At interpreta os tipos, BLANK, BSCALE e BZERO.
- **internal/imaging** transforma coordenadas, calcula percentis 0,5 e 99,9, monta o histograma e renderiza em RGBA no tamanho da área visível.

A janela mantém um trabalhador e um único pedido pendente. Uma nova solicitação cancela a anterior. A leitura em curso pode terminar, mas a publicação confere o contexto antes de atualizar o Fyne. Zoom e contraste reutilizam o quadro decodificado. O limite de 512 MiB se aplica ao quadro de entrada, não ao consumo total do processo.

## Cor

O pacote imaging interpreta BAYERPAT, XBAYROFF e YBAYROFF na ordem armazenada. A interpolação bilinear usa vizinhos válidos da matriz. Na redução de pelo menos 2×, a prévia combina células completas. A amostragem para o histograma inclui as quatro fases Bayer. O ajuste automático alinha as medianas dos canais com o verde e usa uma curva racional para posicionar o fundo perto de 20% do brilho máximo. Os pixels originais permanecem intactos.

## Sessão

Uma segunda rotina percorre os arquivos sequencialmente, mantém miniaturas de 240 × 144 e resultados escalares e descarta o quadro após cada análise. O contexto da sessão impede publicar resultados de uma pasta anterior. A seleção principal usa a fila independente de renderização.

A estimativa de ruído usa 1,4826 vezes o desvio absoluto mediano na região central. Para Bayer, usa a média móvel de 2 × 2. Picos acima de sete vezes o ruído passam por uma estimativa de céu no perímetro de 13 × 13. Momentos de segunda ordem no interior estimam FWHM gaussiana e excentricidade. O inspetor apresenta as medianas dos candidatos aceitos. Gradientes, saturação, campos densos e baixa amostragem podem enviesar a medição.

## Triagem

O índice da sessão identifica a exposição original. A lista de índices visíveis liga filtro, miniaturas, reprodução e barras. A classificação fica separada das miniaturas atualizadas em segundo plano. Um JSON por pasta é substituído após gravar o arquivo temporário. A exportação captura os caminhos escolhidos e cria cada destino de forma exclusiva. O cancelamento é verificado entre blocos de até 4 MiB.

A detecção de rastros usa componentes conexos independentes da janela de FWHM. Aplica um limiar local por blocos de 64 pixels e calcula os eixos de cada componente por momentos geométricos. O alerta exige pelo menos três fontes alongadas com eixos alinhados em cerca de 15 graus de tolerância, representando pelo menos um terço das fontes candidatas. É uma heurística de revisão e pode sinalizar estruturas não estelares.
