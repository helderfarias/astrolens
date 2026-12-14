# AstroLens 1.0.1

## Fluxo de inspeção

Abrir uma exposição, ajustar o contraste para revelar estruturas fracas, ampliar uma estrela e comparar a mesma região nas exposições seguintes. A aplicação funciona offline e abre os arquivos somente para leitura.

A coluna esquerda apresenta miniaturas da sessão. A imagem central tem controles de brilho e stretch e um gráfico de comparação clicável. O inspetor reúne histograma, métricas centrais, níveis e cabeçalho pesquisável. Os painéis podem ser recolhidos individualmente.

## Comportamento observável

- Abrir .fit, .fits ou .fts sem distinção de caixa. Listar os arquivos irmãos em ordem natural pelo nome. As setas esquerda e direita percorrem a lista sem voltar ao início.
- Exibir a primeira imagem 2D suportada, inclusive após uma unidade primária vazia. Indicar o índice da unidade (HDU) e mostrar seus cartões de cabeçalho em ordem, com busca por chave.
- Iniciar com a imagem inteira visível. Zoom centrado no cursor, arraste para deslocar e 1:1 para inspecionar pixels. Preservar zoom e centro ao trocar entre imagens de mesmas dimensões. Reenquadrar quando mudarem.
- Mostrar coordenadas FITS a partir de (1,1) no canto inferior esquerdo, sem correção de orientação celeste. Consultar o valor físico antes do ajuste de contraste. Fora da imagem, limpar a leitura.
- Calcular níveis automáticos por imagem. Ao aplicar os limites, passar ao modo manual. Fixar níveis reaplica os dois limites nas imagens seguintes para comparar brilho. Desmarcar restaura o automático.
- Se a leitura falhar, mostrar nome e motivo, limpar a imagem e permitir avançar. Nunca identificar uma exposição com o nome de outra.

## Recorte inicial

Imagens monocromáticas 2D sem compressão com BITPIX 8, 16, 32, -32 e -64. Reconstruir cores de mosaicos Bayer reconhecidos com opção RAW. Informar formatos incompatíveis. Adiar cubos RGB, empilhamento, edição, catálogo e integração direta com ASIAIR.
