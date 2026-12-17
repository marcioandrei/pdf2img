"""Gera o Manual do Usuário em PDF A4 diagramado (docs/Manual_pdf2img.pdf) via WeasyPrint."""

from pathlib import Path
import weasyprint


ROOT = Path(__file__).resolve().parent.parent
DOCS = ROOT / "docs"
IMAGES = DOCS / "images"
ICON_PATH = ROOT / "assets" / "icon_256.png"
OUT_PDF = DOCS / "Manual_pdf2img.pdf"


def uri(path: Path) -> str:
    return path.resolve().as_uri()


def build_html() -> str:
    icon_uri = uri(ICON_PATH)
    img1 = uri(IMAGES / "01_tela_inicial.png")
    img2 = uri(IMAGES / "02_visualizador_pdf.png")
    img3 = uri(IMAGES / "03_opcoes_sobre.png")
    img4 = uri(IMAGES / "04_progresso_shell.png")

    return rf"""<!DOCTYPE html>
<html lang="pt-BR">
<head>
<meta charset="utf-8" />
<title>Manual do Usuário — pdf2img</title>
<style>
  @page {{
    size: A4 portrait;
    margin: 19mm 17mm 18.5mm 17mm;
    @top-left {{
      content: "pdf2img — Manual do Usuário (v1.0.0)";
      font-family: "Segoe UI", Arial, sans-serif;
      font-size: 7.8pt;
      color: #64748b;
      white-space: nowrap;
      border-bottom: 0.6pt solid #cbd5e1;
      padding-bottom: 4pt;
      margin-bottom: 7pt;
      vertical-align: bottom;
    }}
    @top-center {{
      content: " ";
      border-bottom: 0.6pt solid #cbd5e1;
      padding-bottom: 4pt;
      margin-bottom: 7pt;
    }}
    @top-right {{
      content: "Márcio Guimarães";
      font-family: "Segoe UI", Arial, sans-serif;
      font-size: 7.8pt;
      font-weight: 600;
      color: #475569;
      white-space: nowrap;
      border-bottom: 0.6pt solid #cbd5e1;
      padding-bottom: 4pt;
      margin-bottom: 7pt;
      vertical-align: bottom;
    }}
    @bottom-left {{
      content: "© 2026 Márcio Guimarães. Todos os direitos reservados.";
      font-family: "Segoe UI", Arial, sans-serif;
      font-size: 7.6pt;
      color: #64748b;
      white-space: nowrap;
      border-top: 0.6pt solid #cbd5e1;
      padding-top: 5pt;
      vertical-align: top;
    }}
    @bottom-center {{
      content: " ";
      border-top: 0.6pt solid #cbd5e1;
      padding-top: 5pt;
    }}
    @bottom-right {{
      content: "Página " counter(page) " de " counter(pages);
      font-family: "Segoe UI", Arial, sans-serif;
      font-size: 7.8pt;
      font-weight: 600;
      color: #334155;
      white-space: nowrap;
      border-top: 0.6pt solid #cbd5e1;
      padding-top: 5pt;
      vertical-align: top;
    }}
  }}

  @page cover {{
    margin: 0;
    @top-left {{ content: none; }}
    @top-center {{ content: none; }}
    @top-right {{ content: none; }}
    @bottom-left {{ content: none; }}
    @bottom-center {{ content: none; }}
    @bottom-right {{ content: none; }}
  }}

  * {{
    box-sizing: border-box;
  }}

  body {{
    font-family: "Segoe UI", "Helvetica Neue", Arial, sans-serif;
    font-size: 9.4pt;
    line-height: 1.5;
    color: #1e293b;
    margin: 0;
  }}

  /* ================= COVER PAGE ================= */
  .cover {{
    page: cover;
    width: 210mm;
    height: 297mm;
    background: linear-gradient(160deg, #0b1120 0%, #0f172a 52%, #132238 100%);
    color: #f8fafc;
    position: relative;
    overflow: hidden;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    padding: 20mm 19mm 16mm 19mm;
    page-break-after: always;
  }}

  .cover-accent-top {{
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    height: 4.5mm;
    background: linear-gradient(90deg, #dc2626 0%, #0284c7 45%, #0d9488 100%);
  }}

  .cover-orb {{
    position: absolute;
    top: -40mm;
    right: -35mm;
    width: 130mm;
    height: 130mm;
    border-radius: 50%;
    background: radial-gradient(circle, rgba(2,132,199,0.22) 0%, rgba(13,148,136,0.06) 55%, rgba(15,23,42,0) 75%);
  }}

  .cover-top {{
    position: relative;
    z-index: 2;
  }}

  .cover-brand {{
    display: flex;
    align-items: center;
    gap: 14pt;
    margin-bottom: 18pt;
  }}

  .cover-icon {{
    width: 48pt;
    height: 48pt;
    border-radius: 10pt;
  }}

  .cover-badge {{
    display: inline-block;
    background: rgba(2, 132, 199, 0.22);
    border: 1px solid rgba(56, 189, 248, 0.45);
    color: #7dd3fc;
    font-size: 8.2pt;
    font-weight: 700;
    letter-spacing: 1.2pt;
    text-transform: uppercase;
    padding: 4pt 10pt;
    border-radius: 99pt;
    margin-bottom: 4pt;
  }}

  .cover-version {{
    font-size: 9pt;
    color: #94a3b8;
  }}

  .cover h1 {{
    font-size: 42pt;
    font-weight: 800;
    letter-spacing: -0.8pt;
    margin: 0 0 8pt 0;
    color: #ffffff;
    line-height: 1.05;
  }}

  .cover h1 span {{
    color: #38bdf8;
  }}

  .cover-subtitle {{
    font-size: 12.6pt;
    color: #cbd5e1;
    line-height: 1.45;
    max-width: 160mm;
    margin: 0 0 16pt 0;
  }}

  .cover-pills {{
    display: flex;
    gap: 8pt;
    margin-bottom: 10pt;
  }}

  .cover-pill {{
    background: rgba(30, 41, 59, 0.9);
    border: 1px solid #334155;
    color: #e2e8f0;
    font-size: 8.4pt;
    font-weight: 600;
    padding: 4.5pt 10pt;
    border-radius: 6pt;
    white-space: nowrap;
  }}

  .cover-showcase {{
    position: relative;
    z-index: 2;
    background: rgba(15, 23, 42, 0.65);
    border: 1px solid rgba(148, 163, 184, 0.25);
    border-radius: 10pt;
    padding: 7pt;
    box-shadow: 0 14pt 32pt rgba(0, 0, 0, 0.45);
    text-align: center;
  }}

  .cover-showcase img {{
    width: 100%;
    max-height: 124mm;
    object-fit: contain;
    border-radius: 6pt;
    display: block;
    margin: 0 auto;
  }}

  .cover-footer {{
    position: relative;
    z-index: 2;
    border-top: 1px solid rgba(148, 163, 184, 0.25);
    padding-top: 12pt;
    display: flex;
    justify-content: space-between;
    align-items: flex-end;
  }}

  .cover-meta-grid {{
    display: flex;
    gap: 18pt;
  }}

  .cover-meta-label {{
    font-size: 7pt;
    text-transform: uppercase;
    letter-spacing: 0.9pt;
    color: #64748b;
    margin-bottom: 2pt;
  }}

  .cover-meta-value {{
    font-size: 9pt;
    font-weight: 600;
    color: #f1f5f9;
    white-space: nowrap;
  }}

  .cover-copy {{
    text-align: right;
    font-size: 8pt;
    color: #94a3b8;
    white-space: nowrap;
  }}

  /* ================= TOC BOX ================= */
  .toc-box {{
    background: #f8fafc;
    border: 1px solid #e2e8f0;
    border-radius: 8pt;
    padding: 12pt 16pt;
    margin-bottom: 14pt;
    break-inside: avoid;
  }}

  .toc-title {{
    font-size: 13.5pt;
    font-weight: 800;
    color: #0f172a;
    margin: 0 0 9pt 0;
    padding-bottom: 5pt;
    border-bottom: 2pt solid #0284c7;
  }}

  .toc-list {{
    list-style: none;
    padding: 0;
    margin: 0;
  }}

  .toc-list li {{
    margin-bottom: 4pt;
    border-bottom: 0.5pt dotted #cbd5e1;
    padding-bottom: 2.5pt;
  }}

  .toc-list a {{
    text-decoration: none;
    color: #1e293b;
    display: flex;
    justify-content: space-between;
    font-size: 9.2pt;
    font-weight: 500;
  }}

  .toc-list a::after {{
    content: target-counter(attr(href), page);
    font-weight: 700;
    color: #0284c7;
    margin-left: 10pt;
  }}

  .toc-num {{
    color: #0284c7;
    font-weight: 700;
    margin-right: 6pt;
  }}

  /* ================= SECTION HEADINGS ================= */
  .sec-header {{
    display: flex;
    align-items: center;
    gap: 8pt;
    margin-top: 14pt;
    margin-bottom: 7pt;
    padding-bottom: 3.5pt;
    border-bottom: 1.5pt solid #e2e8f0;
    break-after: avoid;
    page-break-after: avoid;
  }}

  .sec-num {{
    background: #0284c7;
    color: #ffffff;
    font-size: 8.2pt;
    font-weight: 800;
    padding: 2pt 6pt;
    border-radius: 4pt;
    letter-spacing: 0.5pt;
  }}

  h2 {{
    font-size: 12.8pt;
    font-weight: 800;
    color: #0f172a;
    margin: 0;
    break-after: avoid;
    page-break-after: avoid;
  }}

  h3 {{
    font-size: 10.2pt;
    font-weight: 700;
    color: #0369a1;
    margin: 10pt 0 4.5pt 0;
    break-after: avoid;
    page-break-after: avoid;
  }}

  p {{
    margin: 0 0 6.5pt 0;
    text-align: justify;
  }}

  ul, ol {{
    margin: 0 0 8pt 0;
    padding-left: 15pt;
  }}

  li {{
    margin-bottom: 3pt;
  }}

  /* ================= CARDS & CALLOUTS ================= */
  .cards-3 {{
    display: flex;
    gap: 8pt;
    margin: 8pt 0 11pt 0;
    break-inside: avoid;
  }}

  .card {{
    flex: 1;
    background: #f8fafc;
    border: 1px solid #e2e8f0;
    border-top: 2.5pt solid #0284c7;
    border-radius: 6pt;
    padding: 8pt 9pt;
  }}

  .card.teal {{
    border-top-color: #0d9488;
  }}

  .card.slate {{
    border-top-color: #334155;
  }}

  .card-title {{
    font-size: 9.2pt;
    font-weight: 700;
    color: #0f172a;
    margin: 0 0 3.5pt 0;
  }}

  .card p {{
    font-size: 8.4pt;
    line-height: 1.42;
    color: #475569;
    margin: 0;
    text-align: left;
  }}

  .callout {{
    background: #f0f9ff;
    border: 1px solid #bae6fd;
    border-left: 3.5pt solid #0284c7;
    border-radius: 5pt;
    padding: 7.5pt 10pt;
    margin: 8pt 0 10pt 0;
    break-inside: avoid;
  }}

  .callout.teal {{
    background: #f0fdfa;
    border-color: #99f6e4;
    border-left-color: #0d9488;
  }}

  .callout-title {{
    font-size: 8.4pt;
    font-weight: 700;
    color: #0369a1;
    text-transform: uppercase;
    letter-spacing: 0.5pt;
    margin-bottom: 2.5pt;
  }}

  .callout.teal .callout-title {{
    color: #0f766e;
  }}

  .callout p {{
    margin: 0;
    font-size: 8.8pt;
    text-align: left;
  }}

  /* ================= FIGURES & SCREENSHOTS ================= */
  figure.shot {{
    margin: 8pt 0 10pt 0;
    padding: 6pt;
    background: #f8fafc;
    border: 1px solid #cbd5e1;
    border-radius: 7pt;
    text-align: center;
    break-inside: avoid;
    page-break-inside: avoid;
  }}

  figure.shot img {{
    max-width: 94%;
    max-height: 76mm;
    border-radius: 4pt;
    box-shadow: 0 3pt 10pt rgba(15, 23, 42, 0.15);
    display: block;
    margin: 0 auto;
  }}

  figure.shot.compact img {{
    max-width: 64%;
    max-height: 44mm;
  }}

  figcaption {{
    margin-top: 5pt;
    font-size: 8.1pt;
    color: #475569;
    font-style: italic;
  }}

  figcaption strong {{
    font-style: normal;
    color: #0f172a;
  }}

  /* ================= TABLES ================= */
  table {{
    width: 100%;
    border-collapse: collapse;
    margin: 7pt 0 10pt 0;
    font-size: 8.6pt;
    break-inside: avoid;
  }}

  th {{
    background: #0f172a;
    color: #f8fafc;
    font-weight: 700;
    text-align: left;
    padding: 5.2pt 7.5pt;
  }}

  td {{
    padding: 4.8pt 7.5pt;
    border-bottom: 0.6pt solid #e2e8f0;
    vertical-align: top;
  }}

  tr:nth-child(even) td {{
    background: #f8fafc;
  }}

  /* ================= INLINE CODE, KBD & CODE BLOCKS ================= */
  code {{
    font-family: "Cascadia Code", Consolas, "Courier New", monospace;
    font-size: 8.2pt;
    background: #f1f5f9;
    color: #0f172a;
    padding: 0.8pt 3.5pt;
    border-radius: 3pt;
    border: 0.5pt solid #e2e8f0;
  }}

  kbd {{
    font-family: "Segoe UI", Arial, sans-serif;
    font-size: 7.6pt;
    font-weight: 700;
    background: #ffffff;
    color: #0f172a;
    border: 0.8pt solid #94a3b8;
    border-bottom-width: 1.6pt;
    border-radius: 3pt;
    padding: 0.8pt 4pt;
    white-space: nowrap;
  }}

  pre {{
    background: #0f172a;
    color: #e2e8f0;
    font-family: "Cascadia Code", Consolas, "Courier New", monospace;
    font-size: 8pt;
    line-height: 1.48;
    padding: 9pt 11pt;
    border-radius: 6pt;
    border-left: 3pt solid #38bdf8;
    margin: 7pt 0 10pt 0;
    white-space: pre-wrap;
    word-break: break-word;
    break-inside: avoid;
  }}

  .pre-comment {{
    color: #7dd3fc;
  }}

  .credits-card {{
    background: linear-gradient(135deg, #0f172a 0%, #1e293b 100%);
    color: #f1f5f9;
    border-radius: 8pt;
    padding: 12pt 15pt;
    margin-top: 10pt;
    break-inside: avoid;
  }}

  .credits-card h3 {{
    color: #38bdf8;
    margin-top: 0;
    margin-bottom: 5pt;
  }}

  .credits-card p, .credits-card li {{
    color: #cbd5e1;
    font-size: 8.6pt;
  }}

  .credits-card ul {{
    margin-bottom: 0;
  }}

  .credits-card code {{
    background: rgba(255, 255, 255, 0.12);
    color: #e2e8f0;
    border-color: rgba(255, 255, 255, 0.22);
  }}
</style>
</head>
<body>

<!-- ==================== CAPA ==================== -->
<section class="cover">
  <div class="cover-accent-top"></div>
  <div class="cover-orb"></div>

  <div class="cover-top">
    <div class="cover-brand">
      <img class="cover-icon" src="{icon_uri}" alt="Ícone pdf2img" />
      <div>
        <div class="cover-badge">Manual Oficial do Usuário</div>
        <div class="cover-version">Versão 1.0.0 • Windows 10 &amp; Windows 11 (64 bits)</div>
      </div>
    </div>

    <h1>pdf<span>2</span>img</h1>
    <p class="cover-subtitle">
      Visualizador rápido de PDF, exportador de páginas em alta resolução (JPG, PNG e JPX) e extrator de imagens nativas com integração de 1º nível ao Windows Explorer.
    </p>

    <div class="cover-pills">
      <span class="cover-pill">Rust Nativo x64</span>
      <span class="cover-pill">Motor PDFium</span>
      <span class="cover-pill">JPG 4:4:4 • PNG • JPX</span>
      <span class="cover-pill">Menu 1º Nível Win 11</span>
    </div>
  </div>

  <div class="cover-showcase">
    <img src="{img2}" alt="Visualizador pdf2img em execução" />
  </div>

  <div class="cover-footer">
    <div class="cover-meta-grid">
      <div>
        <div class="cover-meta-label">Autoria</div>
        <div class="cover-meta-value">Márcio Guimarães</div>
      </div>
      <div>
        <div class="cover-meta-label">Distribuição</div>
        <div class="cover-meta-value">Instalador .EXE (Inno Setup)</div>
      </div>
      <div>
        <div class="cover-meta-label">Ano</div>
        <div class="cover-meta-value">2026</div>
      </div>
    </div>
    <div class="cover-copy">
      © 2026 Márcio Guimarães<br />
      Todos os direitos reservados.
    </div>
  </div>
</section>

<!-- ==================== SUMÁRIO + CONTEÚDO FLUIDO ==================== -->
<div class="toc-box">
  <div class="toc-title">Sumário</div>
  <ul class="toc-list">
    <li><a href="#sec1"><span><span class="toc-num">01</span>Apresentação e Recursos Principais</span></a></li>
    <li><a href="#sec2"><span><span class="toc-num">02</span>Requisitos do Sistema e Instalação</span></a></li>
    <li><a href="#sec3"><span><span class="toc-num">03</span>Conhecendo a Interface</span></a></li>
    <li><a href="#sec4"><span><span class="toc-num">04</span>Visualização Rápida e Atalhos</span></a></li>
    <li><a href="#sec5"><span><span class="toc-num">05</span>Exportar Todas as Páginas (JPG, PNG e JPX)</span></a></li>
    <li><a href="#sec6"><span><span class="toc-num">06</span>Extrair Imagens Embutidas na Resolução Nativa</span></a></li>
    <li><a href="#sec7"><span><span class="toc-num">07</span>Preferências e Opções</span></a></li>
    <li><a href="#sec8"><span><span class="toc-num">08</span>Integração com o Botão Direito do Windows</span></a></li>
    <li><a href="#sec9"><span><span class="toc-num">09</span>Uso por Linha de Comando (CLI)</span></a></li>
    <li><a href="#sec10"><span><span class="toc-num">10</span>Solução de Problemas, Logs e Direitos Autorais</span></a></li>
  </ul>
</div>

<div class="sec-header" id="sec1">
  <span class="sec-num">01</span>
  <h2>Apresentação e Recursos Principais</h2>
</div>

<p>
  O <strong>pdf2img</strong> é um utilitário nativo de alto desempenho para Windows, escrito em <strong>Rust</strong> com o motor de renderização <strong>PDFium</strong> (Google Chrome) e o codificador <strong>OpenJPEG 2.5</strong>. Foi projetado com foco absoluto em simplicidade, velocidade e fidelidade visual para executar três funções essenciais sem excesso de menus ou dependência de pacotes externos.
</p>

<div class="cards-3">
  <div class="card">
    <div class="card-title">Visualização Rápida</div>
    <p>Janela minimalista e redimensionável que abre PDFs extensos instantaneamente, ajustando a página em tempo real com nitidez HiDPI.</p>
  </div>
  <div class="card teal">
    <div class="card-title">Exportar Páginas</div>
    <p>Converte todas as páginas em <strong>JPG</strong> (4:4:4), <strong>PNG</strong> sem perda ou <strong>JPX</strong> (JPEG 2000) em até 600 DPI com processamento paralelo.</p>
  </div>
  <div class="card slate">
    <div class="card-title">Extrair Imagens</div>
    <p>Extrai imagens embutidas na resolução nativa original (100% dos pixels), com <em>passthrough</em> sem recompressão e deduplicação SHA-256.</p>
  </div>
</div>

<div class="sec-header" id="sec2">
  <span class="sec-num">02</span>
  <h2>Requisitos do Sistema e Instalação</h2>
</div>

<h3>Requisitos Mínimos</h3>
<ul>
  <li><strong>Sistema Operacional:</strong> Windows 10 (64 bits) ou Windows 11 (64 bits — recomendado para o menu de contexto de 1º nível).</li>
  <li><strong>Memória RAM:</strong> 4 GB (8 GB ou mais recomendados para exportação em 600 DPI de livros ou plantas extensas).</li>
  <li><strong>Armazenamento:</strong> ~20 MB livres em disco. O instalador (~7,4 MB) já inclui todas as bibliotecas nativas necessárias (<code>pdfium.dll</code>, <code>openjp2.dll</code> e runtimes).</li>
</ul>

<h3>Passo a Passo da Instalação</h3>
<ol>
  <li>Execute o arquivo <code>pdf2img-1.0.0-setup.exe</code> e autorize a elevação de administrador solicitada pelo Windows.</li>
  <li>Confirme o diretório de destino (padrão: <code>C:\Program Files\pdf2img</code>).</li>
  <li>Na etapa <strong>Tarefas Adicionais</strong>, mantenha marcadas as integrações desejadas:
    <ul>
      <li><strong>Menu de contexto de 1º nível do Windows 11:</strong> instala a extensão COM <code>pdf2img_shell.dll</code> via pacote MSIX assinado para acesso imediato no clique direito.</li>
      <li><strong>Menu de contexto clássico:</strong> registra as ações também em <em>"Mostrar mais opções"</em> (<kbd>Shift</kbd>+<kbd>F10</kbd>) e no Windows 10.</li>
      <li><strong>Registrar em "Abrir com":</strong> adiciona o <strong>pdf2img</strong> à lista de aplicativos para arquivos <code>.pdf</code>.</li>
    </ul>
  </li>
  <li>Finalize o assistente. Para desinstalar no futuro, utilize <em>Configurações → Aplicativos → pdf2img → Desinstalar</em>; o desinstalador remove arquivos, pacote MSIX, certificado local e chaves de registro.</li>
</ol>

<div class="sec-header" id="sec3">
  <span class="sec-num">03</span>
  <h2>Conhecendo a Interface</h2>
</div>

<p>
  A interface do <strong>pdf2img</strong> adota um tema escuro minimalista de alto contraste, com todos os controles essenciais reunidos em uma única barra superior compacta e uma barra de status discreta no rodapé. Ao iniciar o programa sem um documento, a área central recebe arquivos diretamente por arrastar e soltar (<em>Drag &amp; Drop</em>).
</p>

<figure class="shot">
  <img src="{img1}" alt="Tela inicial do pdf2img" />
  <figcaption><strong>Figura 1</strong> — Tela inicial minimalista do pdf2img exibindo a barra superior, o botão central de abertura e a barra de título personalizada.</figcaption>
</figure>

<p>
  Assim que um PDF é aberto, a página preenche o espaço útil da janela no modo <strong>Ajustado à página</strong>, mantendo a proporção correta e exibindo na barra inferior as dimensões físicas em milímetros.
</p>

<figure class="shot">
  <img src="{img2}" alt="Visualizador com documento PDF aberto" />
  <figcaption><strong>Figura 2</strong> — Visualizador com documento A4 aberto em modo "Ajustado à página" (210 × 297 mm), com botões de exportação e extração ativos.</figcaption>
</figure>

<h3>Mapa dos Controles da Barra Superior</h3>
<table>
  <thead>
    <tr>
      <th style="width: 31%;">Controle</th>
      <th>Função</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td><strong>Abrir PDF</strong></td>
      <td>Abre o seletor nativo do Windows filtrado para arquivos <code>.pdf</code> (<kbd>Ctrl</kbd>+<kbd>O</kbd>).</td>
    </tr>
    <tr>
      <td><strong>◀ <code>1</code> / N ▶</strong></td>
      <td>Navega entre páginas ou permite digitar diretamente o número desejado e pressionar <kbd>Enter</kbd>.</td>
    </tr>
    <tr>
      <td><strong>Formato (<code>JPG</code> / <code>PNG</code> / <code>JPX</code>)</strong></td>
      <td>Define o formato de saída utilizado tanto em <strong>Exportar Páginas</strong> quanto em <strong>Extrair Imagens</strong>.</td>
    </tr>
    <tr>
      <td><strong>Resolução (<code>150</code> / <code>300</code> / <code>600</code> / <code>Auto</code>)</strong></td>
      <td>Controla a densidade em DPI usada ao exportar páginas. O padrão inicial é <strong>300 DPI</strong>.</td>
    </tr>
    <tr>
      <td><strong>Exportar Páginas</strong></td>
      <td>Renderiza e salva todas as páginas na pasta com o mesmo nome do PDF (<kbd>Ctrl</kbd>+<kbd>E</kbd>).</td>
    </tr>
    <tr>
      <td><strong>Extrair Imagens</strong></td>
      <td>Extrai todas as imagens embutidas na resolução nativa original no formato selecionado (<kbd>Ctrl</kbd>+<kbd>I</kbd>).</td>
    </tr>
    <tr>
      <td><strong>Opções</strong></td>
      <td>Abre o painel de preferências (qualidade JPG/JPX, deduplicação, abrir pasta ao concluir e Sobre).</td>
    </tr>
  </tbody>
</table>

<div class="sec-header" id="sec4">
  <span class="sec-num">04</span>
  <h2>Visualização Rápida e Atalhos</h2>
</div>

<p>
  O visualizador utiliza uma thread dedicada para o motor PDFium e lê as dimensões de todas as páginas diretamente dos metadados internos do documento (<code>FPDF_GetPageSizeByIndexF</code>). Por isso, mesmo livros com mais de 1.000 páginas abrem em frações de segundo sem travar a interface. Durante o redimensionamento da janela, a GPU escala suavemente a página a 60 FPS e, ao soltar a borda (~110 ms), o PDFium re-renderiza na resolução exata do monitor (incluindo telas 4K / HiDPI).
</p>

<table>
  <thead>
    <tr>
      <th style="width: 40%;">Atalho / Interação</th>
      <th>Ação</th>
    </tr>
  </thead>
  <tbody>
    <tr><td><kbd>Ctrl</kbd> + <kbd>O</kbd></td><td>Abrir arquivo PDF</td></tr>
    <tr><td><kbd>Ctrl</kbd> + <kbd>E</kbd></td><td>Exportar todas as páginas</td></tr>
    <tr><td><kbd>Ctrl</kbd> + <kbd>I</kbd></td><td>Extrair todas as imagens embutidas</td></tr>
    <tr><td><kbd>←</kbd> / <kbd>→</kbd> ou <kbd>PgUp</kbd> / <kbd>PgDn</kbd></td><td>Página anterior / próxima página</td></tr>
    <tr><td>Roda do mouse (em <em>Ajustado à página</em>)</td><td>Folhear páginas rapidamente</td></tr>
    <tr><td><kbd>Home</kbd> / <kbd>End</kbd></td><td>Ir para a primeira / última página</td></tr>
    <tr><td><kbd>Ctrl</kbd> + Roda do mouse ou <kbd>Ctrl</kbd> + <kbd>+</kbd>/<kbd>-</kbd></td><td>Zoom manual (com barras de rolagem automáticas)</td></tr>
    <tr><td><kbd>0</kbd></td><td>Restaurar imediatamente o modo <strong>Ajustado à página</strong></td></tr>
    <tr><td>Arrastar e soltar (<em>Drag &amp; Drop</em>)</td><td>Solte qualquer arquivo <code>.pdf</code> sobre a janela para abri-lo</td></tr>
  </tbody>
</table>

<div class="sec-header" id="sec5">
  <span class="sec-num">05</span>
  <h2>Exportar Todas as Páginas (JPG, PNG e JPX)</h2>
</div>

<p>
  Ao acionar <strong>Exportar Páginas</strong>, o <strong>pdf2img</strong> cria automaticamente uma pasta no mesmo diretório do PDF com o <strong>mesmo nome do arquivo sem a extensão</strong> e utiliza um pipeline produtor-consumidor multi-core: o PDFium renderiza cada página enquanto múltiplas threads codificam e gravam os arquivos em paralelo.
</p>

<div class="callout">
  <div class="callout-title">Estrutura de Saída</div>
  <p>
    PDF de origem: <code>C:\Docs\Relatorio_Anual.pdf</code> &nbsp;→&nbsp; Pasta criada: <code>C:\Docs\Relatorio_Anual\</code><br />
    Arquivos gerados: <code>pagina_001.jpg</code>, <code>pagina_002.jpg</code>, <code>pagina_003.jpg</code> (ou <code>.png</code> / <code>.jpx</code>).
  </p>
</div>

<h3>Formatos de Imagem Disponíveis</h3>
<table>
  <thead>
    <tr>
      <th style="width: 13%;">Formato</th>
      <th style="width: 45%;">Características Técnicas</th>
      <th>Uso Recomendado</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td><strong>JPG</strong></td>
      <td>Qualidade configurável (padrão 96%) com <em>chroma subsampling</em> <strong>4:4:4</strong> para nitidez superior em textos e gráficos finos.</td>
      <td>Uso diário, leitura universal, compartilhamento e equilíbrio ideal entre nitidez e tamanho.</td>
    </tr>
    <tr>
      <td><strong>PNG</strong></td>
      <td>Compressão <strong>sem perdas (lossless)</strong> RGB 8-bit com filtro rápido.</td>
      <td>Diagramas, tabelas, capturas técnicas e preservação fiel pixel a pixel.</td>
    </tr>
    <tr>
      <td><strong>JPX</strong></td>
      <td><strong>JPEG 2000</strong> (container JP2/JPX via OpenJPEG 2.5). Com qualidade em 100%, usa compressão reversível sem perdas.</td>
      <td>Arquivamento científico, publicações e alta fidelidade com compressão avançada.</td>
    </tr>
  </tbody>
</table>

<h3>Resoluções (DPI)</h3>
<table>
  <thead>
    <tr>
      <th style="width: 22%;">Opção</th>
      <th>Comportamento e Dimensão Aproximada (A4)</th>
    </tr>
  </thead>
  <tbody>
    <tr><td><strong>150 DPI</strong></td><td>Rápida e leve (~1240 × 1754 px). Ótima para telas e revisões rápidas.</td></tr>
    <tr><td><strong>300 DPI</strong> <em>(padrão)</em></td><td>Padrão gráfico de alta nitidez (~2480 × 3508 px). Ideal para a maioria dos documentos.</td></tr>
    <tr><td><strong>600 DPI</strong></td><td>Ultra-alta definição (~4960 × 7016 px). Indicada para detalhes finos e impressão profissional.</td></tr>
    <tr><td><strong>Auto (Máx.)</strong></td><td>Inspeciona a resolução nativa das imagens de cada página e aplica entre 300 e 600 DPI automaticamente, respeitando um limite seguro de 10.000 px no lado maior.</td></tr>
  </tbody>
</table>

<div class="sec-header" id="sec6">
  <span class="sec-num">06</span>
  <h2>Extrair Imagens Embutidas na Resolução Nativa</h2>
</div>

<p>
  Diferente da exportação de páginas inteiras, a função <strong>Extrair Imagens</strong> percorre todos os objetos internos do documento (incluindo objetos aninhados em <em>Form XObjects</em>) e grava cada imagem embutida em sua <strong>resolução nativa 100% original</strong>, no formato escolhido na barra superior (<strong>JPG</strong>, <strong>PNG</strong> ou <strong>JPX</strong>).
</p>

<ul>
  <li><strong>Nomenclatura sem colisões:</strong> os arquivos são salvos na mesma pasta <code>&lt;nome_sem_extensao&gt;\</code> com o padrão <code>imagem_p001_001.&lt;ext&gt;</code> (página + índice da imagem), coexistindo perfeitamente com as páginas exportadas (<code>pagina_001.&lt;ext&gt;</code>).</li>
  <li><strong>Passthrough sem recompressão (JPG):</strong> se o formato escolhido for JPG e a imagem original já for JPEG RGB/tons de cinza sem máscara de transparência, os bytes originais são salvos diretamente sem nenhuma perda de geração.</li>
  <li><strong>Transparência preservada (PNG):</strong> imagens com canal alfa ou máscara suave são exportadas em RGBA sem perda.</li>
  <li><strong>Deduplicação inteligente (SHA-256):</strong> logotipos, selos e cabeçalhos repetidos ao longo de dezenas de páginas são identificados pelo hash antes da codificação e gravados apenas uma vez.</li>
  <li><strong>Suporte a miniaturas e formatos complexos:</strong> imagens pequenas (&lt; 32 px) têm os níveis <em>wavelet</em> do OpenJPEG ajustados automaticamente, e imagens CMYK, 1-bit, CCITT ou JBIG2 utilizam fallback automático para garantir extração fiel.</li>
</ul>

<div class="sec-header" id="sec7">
  <span class="sec-num">07</span>
  <h2>Preferências e Opções</h2>
</div>

<p>
  Clique no botão <strong>Opções</strong> no canto superior direito para ajustar as preferências do aplicativo. Todas as configurações são salvas automaticamente em <code>%APPDATA%\MarcioGuimaraes\pdf2img\config\config.json</code> e restauradas na próxima abertura.
</p>

<figure class="shot">
  <img src="{img3}" alt="Painel de Opções do pdf2img" />
  <figcaption><strong>Figura 3</strong> — Painel flutuante de Opções com controle deslizante de qualidade JPG/JPX, deduplicação de imagens, abertura automática da pasta e créditos.</figcaption>
</figure>

<ul>
  <li><strong>Qualidade JPG/JPX (80% – 100%):</strong> define o nível de qualidade (padrão <strong>96%</strong>). Em <strong>100%</strong>, o JPX aplica codificação reversível 100% sem perdas.</li>
  <li><strong>Evitar imagens duplicadas na extração:</strong> ativado por padrão para eliminar cópias repetidas do mesmo elemento gráfico.</li>
  <li><strong>Abrir pasta de destino ao concluir:</strong> abre automaticamente o Windows Explorer na pasta criada assim que a operação termina.</li>
</ul>

<div class="sec-header" id="sec8">
  <span class="sec-num">08</span>
  <h2>Integração com o Botão Direito do Windows</h2>
</div>

<p>
  O <strong>pdf2img</strong> se integra diretamente ao Windows Explorer para máxima agilidade no dia a dia:
</p>

<ul>
  <li><strong>Menu de 1º nível do Windows 11:</strong> clique com o botão direito em qualquer arquivo <code>.pdf</code> e aponte para <strong>pdf2img</strong> para acessar <em>Exportar páginas para JPG</em>, <em>Extrair imagens para JPG</em> ou <em>Abrir no visualizador</em>.</li>
  <li><strong>Menu clássico (Windows 10 / <em>Mostrar mais opções</em>):</strong> exibe diretamente <em>pdf2img: Exportar páginas para JPG</em> e <em>pdf2img: Extrair imagens para JPG</em>.</li>
</ul>

<figure class="shot compact">
  <img src="{img4}" alt="Mini janela flutuante de progresso do pdf2img" />
  <figcaption><strong>Figura 4</strong> — Mini janela flutuante de progresso exibida ao executar exportação ou extração diretamente pelo menu de contexto do Windows Explorer.</figcaption>
</figure>

<div class="callout teal">
  <div class="callout-title">Processamento em Lote (Seleção Múltipla)</div>
  <p>
    Selecione vários arquivos <code>.pdf</code> simultaneamente no Windows Explorer e clique com o botão direito em <strong>pdf2img</strong>. Cada documento terá sua própria pasta criada automaticamente, enquanto a janela compacta acompanha o progresso geral com botão <strong>Cancelar</strong> e fechamento automático ao término.
  </p>
</div>

<div class="sec-header" id="sec9">
  <span class="sec-num">09</span>
  <h2>Uso por Linha de Comando (CLI)</h2>
</div>

<p>
  Além da interface gráfica e do menu de contexto, o executável <code>pdf2img.exe</code> pode ser invocado por scripts PowerShell, arquivos <code>.bat</code> ou fluxos automatizados:
</p>

<pre><span class="pre-comment"># Abrir um PDF no visualizador</span>
pdf2img.exe "C:\Docs\relatorio.pdf"

<span class="pre-comment"># Exportar todas as páginas em PNG a 300 DPI (exibindo janela de progresso)</span>
pdf2img.exe --export-pages --format png --dpi 300 -- "C:\Docs\relatorio.pdf"

<span class="pre-comment"># Extrair imagens em JPX em modo silencioso (headless, sem janela gráfica)</span>
pdf2img.exe --extract-images --format jpx --headless --no-open-folder -- "C:\Docs\relatorio.pdf"</pre>

<table>
  <thead>
    <tr>
      <th style="width: 30%;">Parâmetro</th>
      <th>Descrição</th>
    </tr>
  </thead>
  <tbody>
    <tr><td><code>--export-pages</code></td><td>Exporta todas as páginas de um ou mais arquivos PDF informados.</td></tr>
    <tr><td><code>--extract-images</code></td><td>Extrai todas as imagens embutidas de um ou mais arquivos PDF informados.</td></tr>
    <tr><td><code>--format &lt;jpg|png|jpx&gt;</code></td><td>Define o formato de saída (sobrescreve o salvo nas opções).</td></tr>
    <tr><td><code>--dpi &lt;150|300|600&gt;</code></td><td>Define a resolução em DPI para a exportação de páginas.</td></tr>
    <tr><td><code>--headless</code></td><td>Executa em modo silencioso no terminal, sem abrir interface gráfica.</td></tr>
    <tr><td><code>--no-open-folder</code></td><td>Impede a abertura automática do Windows Explorer ao concluir.</td></tr>
  </tbody>
</table>

<div class="sec-header" id="sec10">
  <span class="sec-num">10</span>
  <h2>Solução de Problemas, Logs e Direitos Autorais</h2>
</div>

<table>
  <thead>
    <tr>
      <th style="width: 34%;">Situação</th>
      <th>Solução Recomendada</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td><strong>Menu de 1º nível não aparece logo após instalar</strong></td>
      <td>Reinicie o processo <em>Windows Explorer</em> no Gerenciador de Tarefas ou faça logoff/login. O menu clássico (<em>Mostrar mais opções</em>) funciona imediatamente.</td>
    </tr>
    <tr>
      <td><strong>Arquivos com caminhos longos ou nomes especiais</strong></td>
      <td>O aplicativo converte automaticamente caminhos acima de 240 caracteres para a sintaxe estendida do Windows (<code>\\?\...</code>), sanitiza espaços/pontos finais no nome da pasta e protege nomes iniciados com hífen (<code>-</code>).</td>
    </tr>
    <tr>
      <td><strong>Erro ao abrir ou processar um PDF específico</strong></td>
      <td>Verifique se o PDF exige senha de abertura ou está corrompido. Os detalhes técnicos são registrados automaticamente no arquivo de log de diagnóstico.</td>
    </tr>
    <tr>
      <td><strong>Local do log de diagnóstico</strong></td>
      <td><code>%APPDATA%\MarcioGuimaraes\pdf2img\config\pdf2img.log</code></td>
    </tr>
  </tbody>
</table>

<div class="credits-card">
  <h3>pdf2img v1.0.0 — Direitos Autorais e Créditos</h3>
  <p>
    <strong>© 2026 Márcio Guimarães. Todos os direitos reservados.</strong><br />
    Desenvolvido em arquitetura nativa Windows x64 com foco em desempenho, simplicidade e fidelidade visual.
  </p>
  <ul>
    <li><strong>Rust</strong> — compilação nativa de alto desempenho e segurança de memória</li>
    <li><strong>PDFium</strong> (Apache-2.0) — renderização e inspeção estrutural de documentos PDF</li>
    <li><strong>OpenJPEG 2.5</strong> (BSD-2-Clause) — codificação padrão ISO JPEG 2000 (<code>.jpx</code>)</li>
    <li><strong>egui / eframe</strong> (MIT / Apache-2.0) — interface gráfica acelerada por GPU</li>
    <li><strong>Inno Setup 6</strong> — empacotamento do instalador nativo <code>.exe</code></li>
  </ul>
</div>

</body>
</html>
"""


def main() -> None:
    html = build_html()
    weasyprint.HTML(string=html, base_url=str(ROOT)).write_pdf(str(OUT_PDF))
    print(f"Manual PDF gerado: {OUT_PDF} ({OUT_PDF.stat().st_size / 1024:.1f} KB)")


if __name__ == "__main__":
    main()
