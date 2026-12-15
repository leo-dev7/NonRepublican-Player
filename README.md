# Nada Republicano Player 🎬📚 (Tauri v2 + Rust Edition)

> **Local Desktop LMS & Study Companion** de altíssima performance construído com **Tauri v2 (Rust Backend) + Vue 3 / TypeScript + Vite** integrado ao **Media Player Classic (MPC-HC / MPC-BE)**.

---

## 🚀 Migração Electron ➔ Tauri v2 Concluída

O aplicativo foi completamente migrado de Electron para **Tauri v2**, mantendo **100% das regras de negócio, funcionalidades, interface e compatibilidade com dados existentes**:

- **Backend em Rust:** Substituição integral do processo principal do Electron e Node.js por Rust nativo com `tokio`, `notify`, `reqwest`, `walkdir`, `image` e `arboard`.
- **Performance Nativa:** Binário final de apenas **~36 MB** (vs 200MB+ no Electron) e uso drásticamente reduzido de memória RAM.
- **Subprocessos Silenciosos:** Chamadas de sistema no Windows usam `.creation_flags(0x08000000)` (`CREATE_NO_WINDOW`) evitando que janelas de terminal pisquem na tela.
- **Persistência Sem Quebras:** O `StorageService` lê e mantém compatibilidade direta com `%APPDATA%\udemy-pobre\course-hub.json` e os arquivos portáteis `.course-hub.json` de cada curso.
- **Frontend Preservado (Zero-Break):** 100% dos componentes Vue 3, Pinia Stores e Tailwind CSS preservados via `src/api/tauri-bridge.ts`.

---

## ✨ Principais Funcionalidades

- **Sincronização Bidirecional com MPC-HC / MPC-BE:**
  - Auto-detecção do executável nos caminhos padrão e K-Lite Codec Pack.
  - Auto-configuração silenciosa da Web Interface no Registro do Windows.
  - Controle de reprodução (Play, Pause, Seek, Velocidade) em tempo real via HTTP polling assíncrono em Rust.
  - Modo *Snap Assist* nativo reposicionando janelas lado a lado.
- **📸 Captura de Frame para Área de Transferência (Clipboard):**
  - Atalho global <kbd>Alt</kbd> + <kbd>S</kbd> e botão de câmera.
  - Inversão de varredura vertical automática (*DirectShow bottom-up DIB*) processada nativamente pela crate `image`.
  - Cópia para o clipboard do sistema via `arboard`.
- **🔍 Busca Global Inteligente (<kbd>Ctrl</kbd> + <kbd>K</kbd>):**
  - Paleta de comandos com busca em tempo real de cursos, módulos, aulas e anexos.
- **📂 Varredura Profunda e Ordenação Natural:**
  - Varredura recursiva de diretórios via Rust `walkdir` e ordenação numérica natural.
  - Monitoramento contínuo de alterações na pasta do curso via crate `notify`.
- **💻 Leitor de Recursos e Código:**
  - Visualizador de código com realce de sintaxe (*highlight.js*).
  - Suporte a Markdown, PDFs e abertura rápida no VS Code ou Explorer.

---

## 🛠️ Tecnologias Utilizadas

- **Backend:** [Tauri v2](https://v2.tauri.app/) + [Rust](https://www.rust-lang.org/)
- **Frontend:** [Vue 3](https://vuejs.org/) (Composition API) + [TypeScript](https://www.typescriptlang.org/)
- **Build Tool:** [Vite 6](https://vitejs.dev/) + [Cargo](https://doc.rust-lang.org/cargo/)
- **State Management:** [Pinia](https://pinia.vuejs.org/)
- **Estilização:** [Tailwind CSS](https://tailwindcss.com/)
- **Ícones:** [Lucide Vue Next](https://lucide.dev/)

---

## 📦 Scripts Disponíveis

```bash
# Rodar frontend separadamente (modo web)
npm run dev:fe

# Compilar frontend
npm run build:fe

# Rodar aplicação Tauri completa em modo desenvolvimento
npm run dev

# Compilar binário de release otimizado
npm run build

# Criar atalho na Área de Trabalho
powershell -ExecutionPolicy Bypass -File scripts/create-desktop-shortcut.ps1
```

O executável otimizado é gerado em:
`C:\Users\leo\Documents\Projeto\target\x86_64-pc-windows-gnu\release\nada-republicano-player.exe`

