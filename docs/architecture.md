# Arquitetura do AstroLens

## Workspace

A dependência segue da aplicação para a biblioteca. A biblioteca não depende do GPUI. O Cargo.toml da raiz define a versão usada pelo Sobre e pelos metadados de empacotamento. Os binários e o cache de compilação ficam fora do Git.

## Aplicação desktop

`apps/desktop/src/main.rs` cria o aplicativo e a janela. O módulo `viewer` detém o estado da sessão, da apresentação e das tarefas em andamento.

| Módulo | Responsabilidade |
| --- | --- |
| `layout` | Composição da janela, zoom, arraste e leitura do cursor |
| `flow` | Seleção, filtros, reprodução, análise em segundo plano e exportação |
| `gallery` | Grade, lista virtualizada, gráfico e miniaturas decodificadas |
| `inspector` | Histograma, níveis e indicadores da exposição |
| `controls` | Controles compartilhados e abertura dos diálogos |
| `dialogs` | Modais com cabeçalho fixo, rolagem e isolamento das interações |

Toda tela adicional abre em modal. A sessão permanece montada sob a janela. A abertura pausa a reprodução e o fechamento descarta a edição não aplicada. A análise pode continuar em segundo plano.

## Biblioteca

Em `crates/astrolens-core/src`, o módulo `exposure` lê imagens pela CFITSIO. Os valores físicos ficam em f64 e os pixels indefinidos são excluídos das estatísticas. As transformações de brilho, níveis e cor alteram apenas a prévia.

A leitura de uma pasta gera miniaturas por amostragem e usa um recorte central com até 1024 × 1024 pixels para análise. O mosaico Bayer exige uma margem adicional para interpolação. O módulo `quality` estima o ruído, os momentos das estrelas e o alinhamento de fontes alongadas. A análise de rastros é independente da medida de FWHM.

O módulo `cache` associa PNG e JSON ao caminho do arquivo. Valida tamanho, data de modificação e resumo SHA-256 da miniatura. A sessão guarda caminhos e métricas. A interface carrega miniaturas visíveis sob demanda. A exposição completa é aberta apenas na seleção. Resultados de uma sessão anterior não podem substituir a atual.

O módulo `session` organiza os arquivos em ordem natural e mantém as classificações em JSON por pasta. A gravação usa arquivo temporário e substituição. A exportação copia os originais sem sobrescrever arquivos existentes.

## Validação

Execute `make test` para verificar os dois pacotes. Os testes sintéticos ficam junto aos módulos e em `crates/astrolens-core/tests`. A variável opcional `ASTROLENS_SAMPLE` inclui um FITS local na comparação entre análise completa e parcial.

Após `make build`, os comandos abaixo verificam a janela nativa em modo de desenvolvimento. O primeiro encerra após renderizar a exposição. O segundo confere a análise da pasta sem abrir uma imagem completa.

```sh
ASTROLENS_SMOKE=1 target/debug/astrolens "/caminho/imagem.fit"
ASTROLENS_SCAN_SMOKE=1 target/debug/astrolens "/caminho/pasta"
```

A análise sob demanda em `viewer/analysis` percorre a sessão completa, uma exposição por vez. O núcleo `analysis` acumula medidas por grupo. A tarefa pertence ao modal e verifica a geração antes de publicar o resultado. Para verificar a janela com uma pasta de teste, execute `ASTROLENS_ANALYSIS_SMOKE=1 target/debug/astrolens "/caminho/pasta"`. O aplicativo encerra após apresentar o relatório.
