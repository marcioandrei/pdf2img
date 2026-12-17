# Manual do Usuário — pdf2img

**Versão:** 1.0.0  
**Plataforma:** Windows 10 / Windows 11 (64 bits)  
**Autor:** Márcio Guimarães  
**Direitos Autorais:** © 2026 Márcio Guimarães. Todos os direitos reservados.

---

## Sumário

1. [Apresentação](#1-apresentação)
2. [Requisitos do Sistema e Instalação](#2-requisitos-do-sistema-e-instalação)
3. [Conhecendo a Interface](#3-conhecendo-a-interface)
4. [Visualização Rápida e Navegação](#4-visualização-rápida-e-navegação)
5. [Exportar Todas as Páginas](#5-exportar-todas-as-páginas)
6. [Extrair Imagens Embutidas](#6-extrair-imagens-embutidas)
7. [Preferências e Opções](#7-preferências-e-opções)
8. [Integração com o Botão Direito do Windows](#8-integração-com-o-botão-direito-do-windows)
9. [Uso por Linha de Comando (CLI)](#9-uso-por-linha-de-comando-cli)
10. [Solução de Problemas e Logs](#10-solução-de-problemas-e-logs)
11. [Direitos Autorais e Créditos](#11-direitos-autorais-e-créditos)

---

## 1. Apresentação

O **pdf2img** é um aplicativo nativo para Windows desenvolvido em **Rust** com o motor **PDFium** (Google Chrome) e codificação **JPEG 2000 (OpenJPEG 2.5)**, projetado para ser extremamente rápido, leve e focado em três tarefas essenciais:

1. **Visualização rápida de arquivos PDF** em uma janela minimalista e redimensionável que ajusta automaticamente a página ao tamanho da janela em alta definição (HiDPI).
2. **Exportação de todas as páginas em imagem** nos formatos **JPG**, **PNG** ou **JPX** (JPEG 2000), com resolução configurável de até 600 DPI e salvamento automático em uma pasta com o mesmo nome do arquivo PDF.
3. **Extração de todas as imagens embutidas** na resolução nativa original (100% dos pixels armazenados no documento), com suporte a **JPG**, **PNG** e **JPX**, *passthrough* sem perda para JPEGs nativos e remoção automática de imagens duplicadas.

Além da interface gráfica, o **pdf2img** se integra diretamente ao **menu de contexto (botão direito) de 1º nível do Windows 11** e ao menu clássico, permitindo exportar páginas ou extrair imagens de um ou vários PDFs simultaneamente sem precisar abrir o programa completo.

---

## 2. Requisitos do Sistema e Instalação

### Requisitos Mínimos
- **Sistema Operacional:** Windows 10 (64 bits) ou Windows 11 (64 bits — recomendado para o menu de contexto de 1º nível).
- **Memória RAM:** 4 GB (8 GB ou mais recomendados para exportação em 600 DPI de documentos extensos).
- **Espaço em Disco:** ~20 MB para a instalação completa (todas as bibliotecas nativas — `pdfium.dll`, `openjp2.dll` e runtimes — já acompanham o instalador).

### Passo a Passo da Instalação
1. Execute o instalador **`pdf2img-1.0.0-setup.exe`** (privilégios de administrador são solicitados para instalar em `Arquivos de Programas` e registrar a extensão do Windows 11).
2. Escolha a pasta de destino (padrão: `C:\Program Files\pdf2img`).
3. Na tela **Tarefas Adicionais**, selecione as integrações desejadas:
   - **Menu de contexto de 1º nível do Windows 11** *(recomendado)*: adiciona `pdf2img` diretamente ao clicar com o botão direito em qualquer `.pdf`.
   - **Menu de contexto clássico**: adiciona as ações também em *"Mostrar mais opções"* (`Shift+F10`) e no Windows 10.
   - **Registrar em "Abrir com"**: permite escolher o **pdf2img** ao abrir arquivos `.pdf`.
   - **Criar atalho na Área de Trabalho** *(opcional)*.
4. Conclua o assistente. Caso o menu de 1º nível do Windows 11 não apareça imediatamente, reinicie o Windows Explorer ou faça logoff/login.

### Desinstalação Limpa
Para remover o aplicativo, utilize **Configurações → Aplicativos → Aplicativos instalados → pdf2img → Desinstalar**. O desinstalador remove automaticamente os arquivos, o pacote MSIX do menu de 1º nível, o certificado de assinatura local e todas as chaves de registro.

---

## 3. Conhecendo a Interface

Ao abrir o **pdf2img** sem um arquivo selecionado, é exibida a tela inicial minimalista pronta para receber documentos por arraste (*Drag & Drop*) ou pelo botão **Abrir arquivo PDF...**.

![Tela inicial minimalista do pdf2img](images/01_tela_inicial.png)  
*Figura 1 — Tela inicial do pdf2img com barra de ferramentas enxuta, área de arrastar e soltar e barra de status.*

Ao abrir um documento PDF, a página é renderizada instantaneamente e ajustada à janela:

![Visualizador do pdf2img com documento PDF aberto](images/02_visualizador_pdf.png)  
*Figura 2 — Visualizador com documento A4 aberto em modo "Ajustado à página", exibindo dimensões reais (210 × 297 mm) e controles de exportação e extração.*

### Elementos da Barra Superior

| Controle | Função |
| :--- | :--- |
| **Abrir PDF** | Abre o seletor de arquivos do Windows para escolher um `.pdf` (`Ctrl+O`). |
| **◀ `[ 1 ] / N` ▶** | Navega entre páginas ou permite digitar o número exato da página e pressionar `Enter`. |
| **Seletor de Formato (`JPG` / `PNG` / `JPX`)** | Define o formato de saída usado tanto em **Exportar Páginas** quanto em **Extrair Imagens**. |
| **Seletor de Resolução (`150` / `300` / `600` / `Auto`)** | Define a resolução (DPI) aplicada na exportação de páginas. Inicia em **300 DPI**. |
| **Exportar Páginas** | Converte todas as páginas do PDF aberto para imagens na pasta homônima (`Ctrl+E`). |
| **Extrair Imagens** | Extrai todas as imagens embutidas no documento na resolução nativa (`Ctrl+I`). |
| **Opções** | Abre o painel de preferências (qualidade, deduplicação, abertura automática da pasta e Sobre). |

---

## 4. Visualização Rápida e Navegação

O visualizador foi desenhado para leitura ágil mesmo em livros e relatórios com centenas de páginas:

- **Abertura instantânea:** as dimensões de todas as páginas são lidas diretamente dos metadados do PDF (`FPDF_GetPageSizeByIndexF`), sem carregar o documento inteiro na memória.
- **Redimensionamento dinâmico (Ajustado à Página):** a página acompanha continuamente o tamanho da janela em tempo real; ao finalizar o redimensionamento, o PDFium re-renderiza a página na resolução exata do monitor (incluindo telas 4K / HiDPI).
- **Arrastar e soltar (*Drag & Drop*):** arraste qualquer arquivo `.pdf` sobre a janela para substituí-lo imediatamente.

### Atalhos de Teclado e Mouse

| Atalho | Ação |
| :--- | :--- |
| `Ctrl + O` | Abrir arquivo PDF |
| `Ctrl + E` | Exportar todas as páginas |
| `Ctrl + I` | Extrair todas as imagens embutidas |
| `←` / `→` ou `PgUp` / `PgDn` | Página anterior / Próxima página |
| `Roda do mouse` (em Ajustado à página) | Avançar ou retroceder páginas |
| `Home` / `End` | Ir para a primeira / última página |
| `Ctrl + Roda do mouse` ou `Ctrl + +` / `Ctrl + -` | Aumentar / diminuir zoom manual |
| `0` | Voltar instantaneamente ao modo **Ajustado à página** |

---

## 5. Exportar Todas as Páginas

A função **Exportar Páginas** renderiza cada página do PDF com qualidade de impressão e salva os arquivos em paralelo (aproveitando múltiplos núcleos da CPU) dentro de uma pasta criada automaticamente no mesmo diretório do PDF, com o **mesmo nome do arquivo sem a extensão `.pdf`**.

**Exemplo:**
- Arquivo de origem: `C:\Documentos\Relatorio_Anual.pdf`
- Pasta gerada: `C:\Documentos\Relatorio_Anual\`
- Arquivos salvos: `pagina_001.jpg`, `pagina_002.jpg`, `pagina_003.jpg` ...

### Guia de Formatos e Resoluções

| Formato | Características Técnicas | Quando Usar |
| :--- | :--- | :--- |
| **JPG** *(padrão)* | Qualidade configurável (padrão 96%) com *chroma subsampling* **4:4:4** (preserva nitidez máxima em textos e linhas finas). | Uso geral, apresentações, envio e armazenamento compacto com alta nitidez. |
| **PNG** | Compressão **sem perdas (*lossless*)** RGB 8-bit. | Gráficos, diagramas técnicos, capturas e arquivamento fiel pixel a pixel. |
| **JPX** | **JPEG 2000** (container JP2/JPX via OpenJPEG 2.5), qualidade PSNR elevada ou reversível sem perdas em 100%. | Arquivamento científico, publicações e alta fidelidade com compressão avançada. |

| Resolução | Descrição |
| :--- | :--- |
| **150 DPI** | Rápida e leve — ideal para visualização em tela e compartilhamento rápido. |
| **300 DPI** *(padrão)* | Padrão gráfico editorial — equilíbrio ideal entre altíssima nitidez e tamanho de arquivo (~2480 × 3508 px em A4). |
| **600 DPI** | Ultra-alta resolução — indicada para detalhes microscópicos, plantas técnicas e impressão profissional. |
| **Auto (Máx.)** | Analisa a resolução nativa das imagens de cada página e aplica entre 300 e 600 DPI automaticamente, respeitando um teto seguro de memória (10.000 px no lado maior). |

---

## 6. Extrair Imagens Embutidas

A função **Extrair Imagens** inspeciona a estrutura interna de todas as páginas (incluindo objetos agrupados em *Form XObjects*) e extrai cada imagem em sua **resolução nativa 100% original**, sem redimensionamento, no formato selecionado (**JPG**, **PNG** ou **JPX**).

**Exemplo:**
- Arquivo de origem: `C:\Documentos\Relatorio_Anual.pdf`
- Pasta gerada: `C:\Documentos\Relatorio_Anual\`
- Arquivos salvos: `imagem_p001_001.jpg`, `imagem_p001_002.jpg`, `imagem_p002_001.jpg` ...

> **Por que os prefixos são diferentes?**  
> Páginas exportadas usam `pagina_NNN.<ext>` e imagens extraídas usam `imagem_pNNN_MMM.<ext>`. Assim, você pode executar as duas ações no mesmo PDF usando a mesma pasta sem que uma sobrescreva a outra.

### Recursos Inteligentes na Extração
- **Zero recompressão (*Passthrough*):** quando o formato escolhido é **JPG** e a imagem dentro do PDF já é um JPEG RGB ou tons de cinza sem máscara de transparência, os bytes originais são gravados diretamente sem perda de geração.
- **Preservação de transparência em PNG:** quando o formato selecionado é **PNG**, imagens com canal alfa/máscara suave são exportadas como **RGBA** preservando a transparência.
- **Deduplicação automática (SHA-256):** livros e relatórios frequentemente repetem o mesmo logotipo ou ornamento em dezenas de páginas. Com a opção ativada (padrão), imagens idênticas são salvas apenas uma vez.
- **Compatibilidade com miniaturas e imagens complexas:** imagens muito pequenas (< 32 px) têm os níveis *wavelet* do JPX ajustados automaticamente, e imagens CMYK, 1-bit, JBIG2 ou CCITT são convertidas com segurança via fallback automático.

---

## 7. Preferências e Opções

Clique em **Opções** no canto superior direito para abrir o painel de configurações persistentes (salvas automaticamente em `%APPDATA%\MarcioGuimaraes\pdf2img\config\config.json`):

![Painel de Opções e Sobre do pdf2img](images/03_opcoes_sobre.png)  
*Figura 3 — Painel flutuante de Opções com ajuste de qualidade JPG/JPX, deduplicação, abertura automática da pasta e informações de versão e direitos autorais.*

- **Qualidade JPG/JPX (80% – 100%):** controla a compressão de JPG e JPX (em **100%**, o JPX utiliza compressão reversível 100% sem perdas). Padrão: **96%**.
- **Evitar imagens duplicadas na extração:** ignora cópias idênticas repetidas ao longo do PDF (padrão: ativado).
- **Abrir pasta de destino ao concluir:** abre automaticamente a pasta criada no Windows Explorer ao finalizar a tarefa (padrão: ativado).

---

## 8. Integração com o Botão Direito do Windows

Após a instalação, clique com o botão direito sobre **um ou vários arquivos `.pdf`** no Windows Explorer:

1. No **1º nível do menu moderno do Windows 11**, passe o mouse sobre **`pdf2img`** para escolher:
   - **Exportar páginas para JPG**
   - **Extrair imagens para JPG**
   - **Abrir no visualizador**
2. No **menu clássico** (*"Mostrar mais opções"* / `Shift+F10` ou Windows 10), as ações **`pdf2img: Exportar páginas para JPG`** e **`pdf2img: Extrair imagens para JPG`** ficam disponíveis diretamente.

Ao acionar uma ação pelo botão direito, o **pdf2img** não abre o visualizador inteiro — em vez disso, exibe uma **mini janela flutuante de progresso** que permite acompanhar a operação, cancelar a qualquer momento e fecha automaticamente ao concluir:

![Mini janela flutuante de progresso do pdf2img](images/04_progresso_shell.png)  
*Figura 4 — Janela compacta de progresso exibida ao acionar a exportação ou extração pelo menu de contexto do Windows Explorer.*

> **Seleção múltipla:** você pode selecionar vários PDFs de uma vez no Windows Explorer e clicar com o botão direito em **pdf2img** — cada arquivo terá sua própria pasta criada automaticamente.

---

## 9. Uso por Linha de Comando (CLI)

O executável `pdf2img.exe` também aceita parâmetros de linha de comando para automação e scripts:

```powershell
# Abrir um PDF no visualizador
pdf2img.exe "C:\Docs\arquivo.pdf"

# Exportar páginas com janela de progresso (JPG, PNG ou JPX)
pdf2img.exe --export-pages --format png --dpi 300 -- "C:\Docs\arquivo.pdf"

# Extrair imagens em modo silencioso (headless, sem janela)
pdf2img.exe --extract-images --format jpx --headless --no-open-folder -- "C:\Docs\arquivo.pdf"
```

### Parâmetros Disponíveis

| Parâmetro | Descrição |
| :--- | :--- |
| `--export-pages` | Exporta todas as páginas dos PDFs informados. |
| `--extract-images` | Extrai todas as imagens embutidas dos PDFs informados. |
| `--format <jpg\|png\|jpx>` | Sobrescreve o formato de saída configurado. |
| `--dpi <150\|300\|600>` | Define a resolução de renderização para `--export-pages`. |
| `--headless` | Executa em modo silencioso sem abrir interface gráfica. |
| `--no-open-folder` | Impede a abertura automática do Windows Explorer ao concluir. |

---

## 10. Solução de Problemas e Logs

| Situação | Como Resolver |
| :--- | :--- |
| **O menu de 1º nível do Windows 11 não aparece após instalar** | Reinicie o processo *Windows Explorer* pelo Gerenciador de Tarefas ou faça logoff/login. As opções no menu clássico (*"Mostrar mais opções"*) ficam ativas imediatamente. |
| **PDF protegido por senha ou corrompido** | O aplicativo exibe a mensagem de erro na barra inferior e grava detalhes técnicos no log de diagnóstico. |
| **Caminhos muito longos ou nomes especiais** | O `pdf2img` aplica automaticamente caminhos estendidos do Windows (`\\?\...`) acima de 240 caracteres e remove espaços/pontos finais inválidos no nome da pasta. |
| **Onde consultar o log de diagnóstico?** | `%APPDATA%\MarcioGuimaraes\pdf2img\config\pdf2img.log` |

---

## 11. Direitos Autorais e Créditos

**pdf2img v1.0.0**  
© 2026 **Márcio Guimarães**. Todos os direitos reservados.

Construído com tecnologias de código aberto de alto desempenho:
- **Rust** — linguagem nativa compilada para Windows x64
- **PDFium** (Apache-2.0) — motor de renderização e inspeção PDF
- **OpenJPEG** (BSD-2-Clause) — codificação JPEG 2000 (`.jpx`)
- **egui / eframe** (MIT / Apache-2.0) — interface gráfica acelerada por GPU
- **Inno Setup** — empacotamento do instalador nativo `.exe`
