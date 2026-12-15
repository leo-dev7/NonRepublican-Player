<script lang="ts">
  import { onMount } from 'svelte'
  import { X, Search, Check, RefreshCw } from 'lucide-svelte'
  import { useSettingsStore } from '../../stores/settingsStore'

  interface Props {
    onClose?: () => void
  }

  let { onClose }: Props = $props()
  const settingsStore = useSettingsStore()

  let form = $state({ ...settingsStore.settings })
  let detectedPath = $state<string | null>(null)
  let detecting = $state(false)
  let saved = $state(false)

  onMount(async () => {
    form = { ...settingsStore.settings }
    if (!form.mpcCustomPath) {
      await detectMpc()
    }
  })

  async function detectMpc() {
    detecting = true
    try {
      const path = await window.api.mpcDetect()
      if (path) {
        detectedPath = path
        form.mpcCustomPath = path
      } else {
        detectedPath = 'Nenhum executável do MPC foi detectado automaticamente nos caminhos padrão.'
      }
    } catch {
      detectedPath = 'Falha ao buscar MPC.'
    } finally {
      detecting = false
    }
  }

  async function save() {
    await settingsStore.update(form)
    saved = true
    setTimeout(() => {
      saved = false
      onClose?.()
    }, 400)
  }
</script>

<div
  role="dialog"
  aria-modal="true"
  tabindex="-1"
  class="fixed inset-0 z-50 flex items-center justify-center p-4"
  onclick={(e) => {
    if (e.target === e.currentTarget) onClose?.()
  }}
  onkeydown={(e) => {
    if (e.key === 'Escape') onClose?.()
  }}
>
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div class="absolute inset-0 bg-black/60 backdrop-blur-sm" onclick={() => onClose?.()}></div>
  <div class="relative w-full max-w-lg bg-zinc-900 rounded-xl border border-zinc-700 shadow-2xl overflow-hidden animate-fade-in select-none">
    <!-- Header -->
    <div class="flex items-center justify-between px-6 py-4 border-b border-zinc-800">
      <h2 class="text-base font-semibold text-zinc-100">Configurações do Player & App</h2>
      <button class="p-1 text-zinc-400 hover:text-white transition-colors" onclick={() => onClose?.()}>
        <X class="w-5 h-5" />
      </button>
    </div>

    <!-- Body -->
    <div class="px-6 py-5 space-y-4 max-h-[70vh] overflow-y-auto text-xs">
      <!-- MPC Path -->
      <div>
        <label for="mpc-path-input" class="block font-medium text-zinc-300 mb-1.5">Caminho do MPC (mpc-hc64.exe / mpc-be64.exe)</label>
        <div class="flex gap-2">
          <input
            id="mpc-path-input"
            bind:value={form.mpcCustomPath}
            class="input-base flex-1 font-mono text-xs"
            placeholder="Ex: C:\Program Files\MPC-HC\mpc-hc64.exe"
          />
          <button
            class="px-3 py-1.5 bg-zinc-800 hover:bg-zinc-700 text-zinc-200 rounded-lg flex items-center gap-1.5 shrink-0 transition-colors"
            disabled={detecting}
            onclick={detectMpc}
          >
            {#if detecting}
              <RefreshCw class="w-3.5 h-3.5 animate-spin" />
            {:else}
              <Search class="w-3.5 h-3.5" />
            {/if}
            <span>Detectar</span>
          </button>
        </div>
        {#if detectedPath}
          <p class="text-[11px] text-emerald-400 mt-1">
            {detectedPath}
          </p>
        {/if}
      </div>

      <!-- Player Type -->
      <div>
        <label for="player-type-select" class="block font-medium text-zinc-300 mb-1.5">Variante do Player</label>
        <select id="player-type-select" bind:value={form.mpcPlayerType} class="input-base text-xs">
          <option value="auto">Auto-detectar</option>
          <option value="mpc-hc">MPC-HC (Media Player Classic Home Cinema)</option>
          <option value="mpc-be">MPC-BE (Media Player Classic Black Edition)</option>
        </select>
      </div>

      <!-- Port -->
      <div>
        <label for="port-input" class="block font-medium text-zinc-300 mb-1.5">Porta da Web Interface (Padrão: 13579)</label>
        <input id="port-input" bind:value={form.webServerPort} type="number" class="input-base w-32 font-mono" />
      </div>

      <!-- Auto-configure Registry -->
      <label class="flex items-start gap-2.5 cursor-pointer pt-1">
        <input
          bind:checked={form.autoConfigRegistry}
          type="checkbox"
          class="mt-0.5 w-4 h-4 rounded bg-zinc-800 border-zinc-600 text-indigo-500 focus:ring-indigo-500"
        />
        <div>
          <span class="text-zinc-200 font-medium">Configurar Registro do Windows automaticamente</span>
          <p class="text-zinc-500 text-[11px] mt-0.5">
            Habilita automaticamente a Web Interface no registro do MPC (EnableWebServer=1) para funcionamento zero-atrito.
          </p>
        </div>
      </label>

      <!-- Autoplay next -->
      <label class="flex items-start gap-2.5 cursor-pointer">
        <input
          bind:checked={form.autoPlayNext}
          type="checkbox"
          class="mt-0.5 w-4 h-4 rounded bg-zinc-800 border-zinc-600 text-indigo-500 focus:ring-indigo-500"
        />
        <div>
          <span class="text-zinc-200 font-medium">Autoplay da Próxima Aula</span>
          <p class="text-zinc-500 text-[11px] mt-0.5">
            Ao terminar um vídeo (99%), abre automaticamente a próxima aula no MPC sem intervenção.
          </p>
        </div>
      </label>

      <!-- Minimize on close (Telegram-style) -->
      <label class="flex items-start gap-2.5 cursor-pointer">
        <input
          bind:checked={form.minimizeOnClose}
          type="checkbox"
          class="mt-0.5 w-4 h-4 rounded bg-zinc-800 border-zinc-600 text-indigo-500 focus:ring-indigo-500"
        />
        <div>
          <span class="text-zinc-200 font-medium">Minimizar ao fechar a janela (estilo Telegram)</span>
          <p class="text-zinc-500 text-[11px] mt-0.5">
            Ao clicar no botão de fechar (X), minimiza o aplicativo em vez de encerrá-lo completamente.
          </p>
        </div>
      </label>

      <!-- Auto-complete threshold -->
      <div>
        <div class="flex justify-between items-center mb-1.5">
          <label for="threshold-range" class="font-medium text-zinc-300">Marcar aula como concluída automaticamente em:</label>
          <span class="font-mono text-indigo-400 font-semibold">{form.autoCompletePercent}%</span>
        </div>
        <input
          id="threshold-range"
          bind:value={form.autoCompletePercent}
          type="range"
          min="50"
          max="100"
          step="5"
          class="w-full accent-indigo-500 cursor-pointer"
        />
      </div>

      <!-- VS Code Command -->
      <div>
        <label for="vscode-cmd-input" class="block font-medium text-zinc-300 mb-1.5">Comando CLI do VS Code / Cursor</label>
        <input id="vscode-cmd-input" bind:value={form.vscodeCommand} class="input-base w-36 font-mono" placeholder="code" />
      </div>
    </div>

    <!-- Footer -->
    <div class="flex justify-end items-center gap-3 px-6 py-4 border-t border-zinc-800 bg-zinc-900/60">
      <button class="btn-ghost" onclick={() => onClose?.()}>Cancelar</button>
      <button class="btn-primary flex items-center gap-1.5" onclick={save}>
        {#if saved}
          <Check class="w-4 h-4" />
        {/if}
        <span>{saved ? 'Salvo!' : 'Salvar Alterações'}</span>
      </button>
    </div>
  </div>
</div>
