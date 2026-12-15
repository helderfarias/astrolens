# AstroLens 1.0.1

[Protótipo Rust com GPUI](rust/README.md) • Execute com `make rust-run`.

Visualizador desktop de exposições FITS em Go e Fyne. Trabalha localmente e abre os originais apenas para leitura.

[Tutorial ilustrado](docs/tutorial.md) · [Baixar tutorial em PDF](docs/tutorial.pdf)

## Executar

Use Go 1.26 e compilador C com CGO. No macOS, instale as ferramentas de linha de comando do Xcode. No Windows, use MinGW-w64 com gcc no PATH.

- Desenvolvimento — `go run .` ou `go run . /caminho/imagem.fit`
- macOS — `make macos` gera `bin/AstroLens.app` com assinatura local ad hoc.
- Windows x64 — gere o ícone com `windres -I . -i packaging/astrolens.rc -O coff -o icon_windows_amd64.syso` e compile com `go build -ldflags="-H windowsgui" -o astrolens.exe .` em ambiente Windows.
- Windows x64 a partir do macOS — instale MinGW-w64 com `brew install mingw-w64` e execute `make windows` para gerar `bin/AstroLens.exe` e `bin/AstroLens-Windows-x64.zip` com o ícone incorporado.
- Validação — `make test` e `make race`. Para testar uma exposição local, defina ASTROLENS_SAMPLE com o caminho e rode `go test -v ./internal/fits`.

## Inspecionar uma sessão

Arraste um arquivo ou use Abrir. Use ↑ ou ← para abrir a exposição anterior e ↓ ou → para abrir a próxima na lista filtrada. Use a roda ou o trackpad para ampliar e arraste para deslocar. Ajustar reenquadra e 1:1 usa a escala da tela. O cursor lê a amostra física original.

O histograma usa contagens em escala logarítmica. Ajuste preto e branco e pressione Enter ou Aplicar. Marque Fixar níveis para comparar exposições. Automático recalcula os limites com as estatísticas da imagem atual.

## Limites

Primeira imagem 2D compatível, até 512 MiB de dados de pixels. Sem descompressão ou correção de orientação celeste. O histograma e os níveis automáticos são aproximados para imagens grandes.

[Fluxo da interface](docs/astrolens.md) · [Arquitetura](docs/architecture.md)

## Prévia em cores

Com BAYERPAT RGGB, GRBG, GBRG ou BGGR, a prévia inicia em cores. Desmarque **Cor · Debayer** para ver o mosaico RAW. Sem um padrão reconhecido, a visualização continua monocromática.

**Auto** ajusta os níveis e o tom médio da prévia em cores. **Reset** usa uma curva linear e os extremos amostrados. Os controles deslizantes ajustam os níveis ao redor da faixa automática. Use os campos numéricos para limites fora dessa faixa.

O histograma RGB representa as amostras do sensor após compensação do fundo. O ajuste visual não substitui calibração fotométrica. O valor sob o cursor continua sendo a amostra original.

## Comparar exposições

Escolha Pasta ou arraste uma pasta. Abrir um arquivo também inicia a análise dos FITS da pasta. A coluna Sessão mostra o progresso e as miniaturas. Clique numa miniatura ou barra para navegar. Reproduzir avança a cada segundo após renderizar. Verde indica aprovação, vermelho indica rejeição e amarelo indica uma favorita. A barra turquesa indica a seleção atual.

Os botões Sessão, Gráfico e Inspetor recolhem painéis. Na aba Visão, Auto restaura brilho e stretch. Níveis permite ajustes numéricos e FITS pesquisa o cabeçalho.

As métricas são estimativas sobre até 1024 × 1024 pixels centrais. FWHM aparece em pixels. Excentricidade próxima de zero indica formas mais circulares. SNR de pico usa o excesso sobre o céu local dividido pelo ruído estimado. Uma barra mínima pode indicar ausência de estrelas detectáveis. Compare arquivos de mesma câmera, escala e filtro. A triagem é manual.

## Triagem e exportação

Use **A** para aprovar, **R** para rejeitar, **F** para favoritar e **U** para voltar ao estado neutro. Cada arquivo tem um único estado. O filtro acima das miniaturas restringe a galeria, o gráfico, as setas e a reprodução. Se o filtro ficar vazio, selecione Todas para rever a sessão.

O AstroLens salva as classificações automaticamente em AstroLens/reviews no diretório de configuração do usuário. No macOS, fica em ~/Library/Application Support/AstroLens/reviews. A associação usa o caminho da pasta e o nome do arquivo. Renomear a pasta ou o arquivo muda essa associação. Substituir um arquivo mantendo o nome mantém a classificação.

Em **Exportar…**, selecione uma ou mais categorias da sessão completa, independentemente do filtro. Apenas Aprovadas vem pré-selecionada se disponível. Selecione Favoritas também para incluí-las. Escolha a pasta de destino. O aplicativo copia os FITS originais sem aplicar o stretch e ignora nomes existentes. Cancelar mantém os arquivos já concluídos. Confira o resumo ao final.

## Filtrar por FWHM

Após a análise, escolha **Acima do limite** no segundo filtro da galeria. As barras laranja indicam exposições para revisão e a linha tracejada mostra o limite. A seleção atual continua turquesa. **Sem medição** agrupa arquivos sem estrelas detectadas, sem escala utilizável ou com erro de leitura. Consulte **Medições** para distinguir os casos, ordenar a sessão e abrir uma imagem. Selecionar uma linha limpa os filtros da galeria.

Em **Limite**, use o cabeçalho de cada imagem, uma escala fixa em segundos de arco por pixel ou pixels. A escala é 206,265 × XPIXSZ (µm efetivos) / FOCALLEN (mm). O cálculo pressupõe que XPIXSZ já inclui o binning. O FWHM angular é a largura em pixels multiplicada pela escala. Sem dados de escala na sessão, o padrão é pixels.

O limite automático considera toda a sessão, inclusive exposições fora do filtro manual. Com cinco ou mais medidas válidas, usa mediana + 3 × 1,4826 × MAD. MAD é a mediana das distâncias absolutas à mediana. Se MAD for zero, usa 120% da mediana. Com menos de cinco, informe um limite manual. Só valores estritamente superiores são sinalizados. Para voltar ao automático, limpe o campo de máximo.

Compare exposições de uma mesma configuração. O filtro é relativo e pode deixar passar uma sessão inteira fora de foco. A estimativa central por momentos não reproduz o ajuste de PSF do PixInsight. Configurações de FWHM valem até abrir outra sessão. A avaliação não altera a triagem manual nem restringe a exportação por categoria.

### Aprovação em lote

Clique em **Aprovar todas…** abaixo dos atalhos de triagem. Se o filtro exibir parte da sessão, escolha entre o filtro atual e a sessão inteira. Sem resultados no filtro, só a sessão inteira fica disponível. Confira as contagens antes de confirmar. A operação substitui as classificações das exposições selecionadas, incluindo favoritas e rejeitadas, sem modificar os arquivos FITS.

### Possível rastro

Uma faixa rosa dentro da barra indica fontes alongadas com orientação semelhante na região central. Clique na barra para inspecionar a imagem ou selecione **Possível rastro** no segundo filtro. O alerta independe do FWHM e da classificação manual. As suspeitas ficam fora de **Dentro do limite** e, após a análise, a aprovação em lote as ignora por padrão. Marque **Incluir possíveis rastros** para incluí-las.

A análise não altera aprovações anteriores. Antes de exportar, revise as suspeitas já aprovadas. A ausência do alerta não garante estrelas redondas, especialmente em campos com poucas estrelas ou com rastros só nas bordas.
