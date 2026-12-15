# AstroLens · Visualização FITS

O AstroLens abre os arquivos locais em modo de leitura. As classificações e o cache são independentes dos originais. Veja o [guia rápido](tutorial.md) para os comandos e atalhos.

## Comportamento

- Abrir uma pasta inicia a análise sem selecionar a primeira exposição. Abrir um arquivo carrega a exposição e identifica as demais na mesma pasta.
- As extensões aceitas na galeria são FIT, FITS e FTS, em qualquer combinação de maiúsculas e minúsculas.
- A leitura seleciona a primeira imagem 2D compatível. O cabeçalho e a amostra física pertencem à exposição selecionada.
- As coordenadas começam em (1, 1) no canto inferior esquerdo. A prévia não aplica correção de orientação celeste.
- Trocar de exposição preserva o enquadramento quando as dimensões coincidem. Uma mudança de dimensões reenquadra a imagem.
- A triagem é manual. FWHM e possíveis rastros orientam a revisão. O filtro da galeria não restringe as categorias de exportação.

## Limites

- CFITSIO em modo de leitura, primeira imagem 2D, amostras físicas em f64 e origem FITS embaixo à esquerda. A prévia aceita até 48 milhões de pixels e 16384 por eixo. Pixels BLANK ficam fora das estatísticas.
- A CPU calcula percentis, histograma amostrado, interpolação Bayer e contraste em paralelo com Rayon. A GPU apresenta a textura e aplica zoom e deslocamento. Ao reduzir imagens grandes em pelo menos 2×, a prévia usa blocos de 2 × 2 pixels. Ao ampliar, o aplicativo volta à resolução original. A leitura do cursor sempre usa a amostra original.
- O pacote macOS depende da instalação local da CFITSIO. A distribuição para Windows ainda precisa de validação nativa.
