# AstroLens Rust • protótipo 0.1.0

Esta branch mantém a aplicação Go 1.0.1 na raiz. A versão Rust usa GPUI e compartilha as classificações da versão Go. Evite classificar a mesma pasta nos dois aplicativos ao mesmo tempo.

## Executar no macOS

Use Rust estável com Cargo, as ferramentas de linha de comando do Xcode, pkg-config e CFITSIO. Com Homebrew, instale as bibliotecas com `brew install pkg-config cfitsio`. O GPUI 0.2.2 compila os shaders Metal em tempo de execução.

Na raiz do repositório, execute `make rust-run` ou `make rust-macos`. O segundo comando gera uma compilação local de desenvolvimento em `bin/AstroLens-Rust.app`, dependente da CFITSIO instalada no Mac.

## Inspecionar uma sessão

- Abra um arquivo ou uma pasta, arraste para a janela ou execute `cargo run --locked --manifest-path rust/Cargo.toml -- "/caminho/imagem.fit"`. A sessão inclui os arquivos FIT, FITS e FTS da pasta em ordem natural.
- Ao abrir uma pasta, a barra mostra o progresso da análise. A grade usa miniaturas de até 240 × 144 e a análise lê a região central na resolução original. Clique numa imagem para carregar o FITS completo. **‹ Miniaturas** ou **Esc** libera a exposição e volta à grade. Abrir um arquivo específico carrega essa exposição diretamente.
- Use as setas, as miniaturas ou as barras do gráfico. **Espaço** inicia ou pausa a reprodução. **Sessão**, **Gráfico** e **Dados** recolhem painéis. Em janelas estreitas, os dois painéis laterais alternam.
- Use a roda para ampliar ao redor do cursor. Arraste para deslocar. **Ajustar** reenquadra e **1:1** usa um pixel físico da tela por pixel da imagem. O rodapé mostra coordenadas com origem FITS e o valor original.
- **Cor** alterna a reconstrução Bayer com RAW. **Auto** restaura o contraste automático. **Linear** usa os extremos da imagem. Em **Dados**, as duas barras sob o histograma ajustam preto e branco. Ajuste brilho e stretch pelas barras ou botões.
- **Níveis** permite digitar valores e fixá-los para comparar imagens. Clique em cada campo e confirme com Enter. Em **FITS**, clique em **Pesquisar** e digite parte do cartão. Esc encerra a digitação ou volta à imagem.

## Janelas modais

**Exportar**, **Sobre**, **Níveis**, **FITS**, **Limite**, **Medições** e **Aprovar todas** abrem sobre o visualizador. A reprodução pausa e os atalhos da sessão ficam bloqueados. Use **Fechar** ou **Esc** para voltar à imagem. Alterações já aplicadas permanecem. Em **Medições**, selecionar uma linha fecha a janela e abre a exposição escolhida.

## Cache de miniaturas

A primeira leitura salva um PNG e um JSON de medições por exposição em `~/.cache/astrolens/thumbnails/v1/`. A sessão guarda os caminhos e o GPUI decodifica as miniaturas visíveis sob demanda. A reabertura verifica o caminho, o tamanho e a data de modificação do FITS e a integridade do PNG. Miniaturas ausentes ou danificadas são geradas novamente.

Para forçar a recriação, feche o aplicativo e remova apenas a pasta `~/.cache/astrolens/thumbnails/v1/`. Essa limpeza também libera espaço ocupado por imagens que mudaram de pasta. As classificações ficam separadas em `AstroLens/reviews`.

## Qualidade e triagem

Clique no nome da métrica para alternar FWHM, excentricidade, SNR, estrelas, fundo e ruído. Em **Medições**, escolha a métrica e a ordem. Clique numa linha para abrir a exposição e limpar os filtros.

**Limite** usa pixels, escala fixa ou 206,265 × XPIXSZ / FOCALLEN. A partir de cinco medidas válidas, o limite automático usa a mediana mais três desvios absolutos medianos corrigidos por 1,4826. Se o desvio for zero, usa 120% da mediana. Para voltar ao automático, clique em **Máximo** e confirme vazio.

Clique sucessivamente nos filtros da galeria para percorrer as categorias. A seleção aparece em turquesa. Laranja indica FWHM acima do limite. A faixa rosa indica possível rastro, mesmo com FWHM baixo. A análise usa até 1024 × 1024 pixels centrais. Revise visualmente as suspeitas.

- **A** aprova, **R** rejeita, **F** favorita e **U** volta a neutra. O aplicativo salva as classificações em JSON por pasta em `~/Library/Application Support/AstroLens/reviews` no macOS.
- **Aprovar todas…** permite escolher a sessão ou o filtro atual depois da análise. A confirmação substitui classificações anteriores e exclui possíveis rastros por padrão.
- **Exportar** copia os originais das categorias selecionadas na sessão inteira. Confira os rastros já aprovados. Arquivos existentes são preservados. Cancelar mantém as cópias concluídas.

## Verificar

Na raiz, use `make rust-test`. Defina ASTROLENS_SAMPLE com o caminho de um FITS para incluir uma exposição local nos testes. Para um teste nativo, execute `ASTROLENS_SMOKE=1 rust/target/debug/astrolens "/caminho/imagem.fit"`. A janela fecha após a primeira pintura bem-sucedida. Para verificar a análise sem abrir a imagem inteira, use `ASTROLENS_SCAN_SMOKE=1 rust/target/debug/astrolens "/caminho/pasta"` e confira a contagem de miniaturas.

## Escopo

- CFITSIO em modo de leitura, primeira imagem 2D, amostras físicas em f64 e origem FITS embaixo à esquerda. A prévia aceita até 48 milhões de pixels e 16384 por eixo. Pixels BLANK ficam fora das estatísticas.
- A CPU calcula percentis, histograma amostrado, interpolação Bayer e contraste em paralelo com Rayon. A GPU apresenta a textura e aplica zoom e deslocamento. Ao reduzir imagens grandes em pelo menos 2×, a prévia usa blocos de 2 × 2 pixels. Ao ampliar, o aplicativo volta à resolução original. A leitura do cursor sempre usa a amostra original.
- Windows e distribuição independente das bibliotecas do Mac ainda não foram validados.
