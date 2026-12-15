# Nada Republicano Player 🎬📚

> **Local Desktop LMS & Study Companion** de altíssima performance construído com **Tauri v2 (Rust) + Svelte 5 + TypeScript + Vite**, integrado ao **Media Player Classic (MPC-HC / MPC-BE)**.

---

## ⚡ Por que Tauri v2?

A arquitetura em **Tauri v2 com backend em Rust** traz ganhos reais para quem passa horas estudando com múltiplos vídeos, PDFs e anotações abertas:

- **Binário Ultra-Compacto:** Ao utilizar a WebView nativa do sistema operacional (WebView2 no Windows) em vez de empacotar um navegador inteiro, o executável final fica em torno de **~36 MB**.
- **Baixo Consumo de RAM e CPU:** O backend em Rust (`tokio`, `notify`, `walkdir`, `reqwest`, `image`, `arboard`) garante inicialização quase instantânea e uso mínimo de memória, deixando os recursos do computador livres para o player de vídeo e IDEs.
- **Execução Nativa e Silenciosa:** Integrações com o sistema operacional e chamadas de subprocessos no Windows rodam com `CREATE_NO_WINDOW`, sem janelas de terminal piscando na tela.
- **Segurança com Capabilities:** Acesso a sistema de arquivos, diálogos, atalhos globais e clipboard controlado de forma granular pelo modelo de permissões do Tauri v2.
- **Persistência Portátil:** Progresso, estado e metadados são salvos localmente e em arquivos portáteis `.course-hub.json` dentro de cada curso, facilitando backups e migração entre máquinas.

---

## ✨ Principais Funcionalidades

- **Sincronização Bidirecional com MPC-HC / MPC-BE:**
  - Auto-detecção do executável nos caminhos padrão e no K-Lite Codec Pack.
  - Auto-configuração silenciosa da *Web Interface* no Registro do Windows.
  - Controle de reprodução (Play, Pause, Seek, Velocidade) em tempo real via polling HTTP assíncrono em Rust.
  - Modo *Snap Assist* nativo para posicionar o player e o painel de estudos lado a lado.
- **📸 Captura de Frame para Área de Transferência:**
  - Atalho global <kbd>Alt</kbd> + <kbd>S</kbd> e botão de câmera na interface.
  - Processamento nativo em Rust (`image`) com inversão vertical automática quando necessário e cópia direta para o clipboard (`arboard`).
- **🔍 Busca Global Inteligente (<kbd>Ctrl</kbd> + <kbd>K</kbd>):**
  - Paleta de comandos com busca instantânea em cursos, módulos, aulas e anexos.
- **📂 Varredura Profunda e Monitoramento em Tempo Real:**
  - Leitura recursiva de pastas com `walkdir` e ordenação numérica natural.
  - Monitoramento automático de novos arquivos ou alterações no diretório do curso via `notify`.
- **💻 Leitor de Recursos, Código e Caderno Markdown:**
  - Visualizador de código com realce de sintaxe (`highlight.js`), leitor de Markdown/PDF e anotações integradas.
  - Abertura rápida de arquivos no VS Code ou no Windows Explorer.

---

## 🛠️ Tecnologias Utilizadas

- **Backend & Desktop Runtime:** [Tauri v2](https://v2.tauri.app/) + [Rust](https://www.rust-lang.org/)
- **Frontend:** [Svelte 5](https://svelte.dev/) + [TypeScript](https://www.typescriptlang.org/)
- **Build & Bundler:** [Vite 6](https://vitejs.dev/) + [Cargo](https://doc.rust-lang.org/cargo/)
- **Estilização & Ícones:** [Tailwind CSS](https://tailwindcss.com/) + [Lucide Svelte](https://lucide.dev/)
- **Conteúdo & Markdown:** [Marked](https://marked.js.org/) + [Highlight.js](https://highlightjs.org/)

---

## 🚀 Passo a Passo para Configuração e Uso

Siga as etapas abaixo para compilar, configurar e utilizar o player no Windows:

### 1. Pré-requisitos

Certifique-se de ter instalado em sua máquina:

- **Windows 10 ou 11** (com **Microsoft Edge WebView2 Runtime** — já vem pré-instalado na maioria dos sistemas).
- **Node.js** (v18+ recomendado) e **npm**.
- **Rust e Cargo** instalados via [rustup.rs](https://rustup.rs/).
- **Toolchain C/C++ para Windows:**
  - **MSVC** (Visual Studio Build Tools com "Desenvolvimento para desktop com C++"), **ou**
  - **MinGW-w64** (caso utilize o target `x86_64-pc-windows-gnu`).
- *(Opcional, recomendado)* **MPC-HC** ou **MPC-BE** (ou K-Lite Codec Pack) para utilizar a reprodução externa sincronizada.

### 2. Clonar o repositório e instalar dependências

```bash
git clone https://github.com/leo-dev7/NonRepublican-Player.git
cd NonRepublican-Player
npm install
```

### 3. Ajustar configuração de build (se necessário)

O repositório contém configurações locais de build em `src-tauri/.cargo/config.toml` e `scripts/run-tauri.cjs` apontando para um diretório `target` externo e para o target `x86_64-pc-windows-gnu`.

- Se você estiver utilizando a toolchain padrão do Windows (**MSVC**) ou quiser compilar na pasta padrão do projeto:
  - Remova ou ajuste o `target-dir` e `[target.x86_64-pc-windows-gnu]` em `src-tauri/.cargo/config.toml`, **ou**
  - Execute diretamente os comandos padrão do Tauri CLI (`npx tauri dev` / `npx tauri build`).

### 4. Executar ou compilar o aplicativo

```bash
# Rodar em modo de desenvolvimento (frontend + backend Tauri)
npm run dev
# ou diretamente via Tauri CLI:
npx tauri dev

# Compilar o executável final de produção
npm run build
# ou diretamente via Tauri CLI:
npx tauri build
```

> **Dica:** Para criar um atalho na Área de Trabalho no Windows, você pode usar o script:
> ```powershell
> powershell -ExecutionPolicy Bypass -File scripts/create-desktop-shortcut.ps1
> ```

### 5. Primeiro uso no Player

1. **Importe um curso:** Na tela inicial, clique no card de importação ou arraste e solte a pasta do curso diretamente na janela do aplicativo.
2. **Configure o MPC-HC / MPC-BE (opcional):**
   - Abra as **Configurações** do player caso queira verificar ou informar manualmente o caminho do executável do MPC.
   - Na maioria das instalações padrão, o aplicativo detecta o MPC automaticamente e habilita a *Web Interface* (porta padrão `13579`) sem necessidade de configuração manual.
3. **Comece a estudar:**
   - Navegue pelos módulos e aulas na barra lateral.
   - Use <kbd>Ctrl</kbd> + <kbd>K</kbd> para buscar qualquer aula ou material anexo rapidamente.
   - Use <kbd>Alt</kbd> + <kbd>S</kbd> para capturar um frame da aula diretamente para a área de transferência e colar nas suas anotações.

---

## 📦 Outros Scripts Disponíveis

```bash
# Rodar apenas o frontend (Vite) no navegador
npm run dev:fe

# Compilar apenas os arquivos estáticos do frontend
npm run build:fe
```
