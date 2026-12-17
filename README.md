# pdf2img

**Visualizador rápido de PDF, exportador de páginas em alta resolução (JPG / PNG / JPX) e extrator de imagens nativas para Windows — com integração ao menu de contexto de 1º nível do Windows 11.**

> © 2026 **Márcio Guimarães**. Todos os direitos reservados.

![Visualizador pdf2img](docs/images/02_visualizador_pdf.png)

---

## Principais Recursos

- **Visualizador minimalista e redimensionável:** abre PDFs instantaneamente (inclusive documentos com centenas de páginas), ajustados automaticamente ao tamanho da janela (*Fit to Page*) com re-renderização HiDPI dinâmica e *Drag & Drop*.
- **Exportação de todas as páginas:** converte cada página em **JPG** (alta qualidade 4:4:4), **PNG** (*lossless*) ou **JPX** (JPEG 2000 via OpenJPEG 2.5) em **150 / 300 / 600 DPI** ou **Auto (Máx.)**, com codificação paralela multi-core e salvamento automático em `<pasta_do_pdf>\<nome_sem_extensao>\`.
- **Extração de imagens embutidas na resolução nativa:** extrai todas as imagens (incluindo *Form XObjects*) em **JPG** (*passthrough* sem recompressão para JPEGs RGB nativos), **PNG** (preservando transparência) ou **JPX**, com deduplicação automática por SHA-256.
- **Integração nativa com o Windows Explorer:**
  - Menu de contexto de **1º nível do Windows 11** (`IExplorerCommand` + Sparse Package MSIX assinado) com suporte a seleção múltipla.
  - Menu de contexto **clássico** (*"Mostrar mais opções"* / Windows 10) e registro em *"Abrir com"*.
  - Mini janela flutuante de progresso com cancelamento e abertura automática da pasta de destino.
- **Rápido e compacto:** escrito em **Rust** + **PDFium** + **OpenJPEG**, empacotado em um instalador `.exe` (Inno Setup) de ~7,4 MB sem dependências externas.

---

## Documentação

- **Manual Completo (Markdown):** [docs/MANUAL.md](docs/MANUAL.md)
- **Manual Completo (PDF A4 Diagramado):** [docs/Manual_pdf2img.pdf](docs/Manual_pdf2img.pdf)

---

## Telas do Aplicativo

| Tela Inicial | Opções e Preferências | Progresso via Botão Direito |
| :---: | :---: | :---: |
| ![Tela Inicial](docs/images/01_tela_inicial.png) | ![Opções](docs/images/03_opcoes_sobre.png) | ![Progresso Shell](docs/images/04_progresso_shell.png) |

---

## Como Compilar a partir do Código-Fonte

### Pré-requisitos
- **Windows 10/11 (x64)** com **Visual Studio Build Tools (MSVC)**
- **Rust** (`x86_64-pc-windows-msvc`)
- **Windows SDK** (`makeappx.exe` e `signtool.exe`) — para empacotar a extensão de 1º nível do Windows 11
- **Inno Setup 6** (`ISCC.exe`) — para gerar o instalador `.exe`
- Binários nativos em `third_party/`:
  - `third_party/bin/pdfium.dll` ([pdfium-binaries](https://github.com/bblanchon/pdfium-binaries))
  - `third_party/openjpeg/openjpeg-v2.5.4-windows-x64/` ([OpenJPEG](https://github.com/uclouvain/openjpeg)) e `third_party/bin/openjp2.dll`

### Build Completo + Instalador `.exe`
```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File installer\build_release.ps1
```
O instalador final é gerado em `dist\pdf2img-1.0.0-setup.exe`.

---

## Estrutura do Projeto

```text
PDF2IMG/
├── src/                # Aplicativo principal (GUI egui, motor PDFium, exportador, extrator, wrapper JPX)
├── shell_ext/          # Extensão COM nativa (pdf2img_shell.dll) para 1º nível do Windows 11
├── msix/               # Manifesto e assets do Sparse Package (AppxManifest.xml)
├── installer/          # Script Inno Setup (pdf2img.iss), scripts de registro e build_release.ps1
├── assets/             # Ícone multi-resolução (.ico) e PNG
└── docs/               # Manual em Markdown, Manual em PDF A4 e capturas de tela reais
```
