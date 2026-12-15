<script lang="ts">
  import { onMount, onDestroy } from 'svelte'
  import {
    BookOpen,
    Search,
    Settings,
    History,
    ChevronDown,
    FolderPlus,
    Folder,
    Minus,
    Square,
    X
  } from 'lucide-svelte'
  import type { MpcPlaybackState } from '@shared/types/mpc'
  import { useCourseStore } from '../../stores/courseStore'
  import { useSettingsStore } from '../../stores/settingsStore'

  interface Props {
    mpcConnected?: boolean
    mpcState?: MpcPlaybackState
    onOpenCommandPalette?: () => void
    onOpenSettings?: () => void
    onGoDashboard?: () => void
    onOpenCourse?: (id: string) => void
  }

  let {
    mpcConnected = false,
    mpcState = 'disconnected',
    onOpenCommandPalette,
    onOpenSettings,
    onGoDashboard,
    onOpenCourse
  }: Props = $props()

  const courseStore = useCourseStore()
  const settingsStore = useSettingsStore()
  let showRecentDropdown = $state(false)

  function toggleRecentDropdown() {
    showRecentDropdown = !showRecentDropdown
  }

  function handleSelectRecent(courseId: string) {
    showRecentDropdown = false
    onOpenCourse?.(courseId)
  }

  async function handleImportFolder() {
    showRecentDropdown = false
    const folderPath = await window.api.selectFolder()
    if (folderPath) {
      const course = await courseStore.importCourse(folderPath)
      if (course) {
        onOpenCourse?.(course.id)
      }
    }
  }

  function handleClickOutside(e: MouseEvent) {
    const target = e.target as HTMLElement
    if (!target.closest('.recent-dropdown-container')) {
      showRecentDropdown = false
    }
  }

  function handleMinimize() {
    window.api.windowMinimize?.()
  }

  function handleMaximize() {
    window.api.windowMaximize?.()
  }

  function handleClose() {
    const minimizeOnClose = settingsStore.settings.minimizeOnClose !== false
    window.api.windowClose?.(minimizeOnClose)
  }

  function handleTitleBarMouseDown(e: MouseEvent) {
    if ((e.target as HTMLElement).closest('.app-no-drag')) return
    if (e.detail === 2) {
      handleMaximize()
    } else {
      import('@tauri-apps/api/window').then(({ getCurrentWindow }) => {
        getCurrentWindow().startDragging().catch(() => {})
      }).catch(() => {})
    }
  }

  onMount(() => {
    window.addEventListener('click', handleClickOutside)
  })

  onDestroy(() => {
    window.removeEventListener('click', handleClickOutside)
  })
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  class="h-10 flex items-center justify-between pl-3 pr-0 bg-zinc-950/95 backdrop-blur-md border-b border-zinc-800/90 shrink-0 select-none app-drag"
  data-tauri-drag-region
  onmousedown={handleTitleBarMouseDown}
>
  <!-- Left -->
  <div class="flex items-center gap-3 app-no-drag">
    <button
      class="flex items-center gap-2 text-sm font-bold text-zinc-200 hover:text-white transition-colors group"
      onclick={() => onGoDashboard?.()}
    >
      <span class="p-1 rounded-lg bg-gradient-to-br from-indigo-500/25 to-violet-500/20 border border-indigo-500/30 text-indigo-400 group-hover:border-indigo-400/50 transition-colors">
        <BookOpen class="w-3.5 h-3.5" />
      </span>
      <span class="tracking-tight">Nada Republicano Player</span>
    </button>

    <!-- Recent Courses Dropdown -->
    <div class="relative recent-dropdown-container">
      <button
        class="flex items-center gap-1.5 px-2 py-0.5 rounded text-xs font-medium text-zinc-400 hover:text-zinc-200 hover:bg-zinc-800 transition-colors"
        title="Ver cursos recentes"
        onclick={toggleRecentDropdown}
      >
        <History class="w-3.5 h-3.5 text-zinc-400" />
        <span>Cursos Recentes</span>
        <ChevronDown class="w-3 h-3 text-zinc-500" />
      </button>

      {#if showRecentDropdown}
        <div
          class="absolute top-full left-0 mt-1 w-72 bg-zinc-900 border border-zinc-800 rounded-xl shadow-2xl py-1.5 z-50 overflow-hidden"
        >
          <div class="px-3 py-1.5 text-[10px] font-semibold uppercase tracking-wider text-zinc-400 border-b border-zinc-800/80">
            Histórico de Cursos
          </div>

          {#if courseStore.recentCourses.length === 0}
            <div class="px-3 py-3 text-xs text-zinc-500 text-center">
              Nenhum curso recente
            </div>
          {:else}
            <div class="max-h-60 overflow-y-auto divide-y divide-zinc-800/40">
              {#each courseStore.recentCourses as recent (recent.id)}
                <button
                  class="w-full text-left px-3 py-2 hover:bg-zinc-800/70 transition-colors flex flex-col gap-0.5 group"
                  onclick={() => handleSelectRecent(recent.id)}
                >
                  <div class="text-xs font-semibold text-zinc-200 group-hover:text-indigo-400 truncate">
                    {recent.title}
                  </div>
                  <div class="text-[10px] text-zinc-500 truncate flex items-center gap-1 font-mono">
                    <Folder class="w-2.5 h-2.5 shrink-0" />
                    <span>{recent.rootPath}</span>
                  </div>
                </button>
              {/each}
            </div>
          {/if}

          <div class="p-1 border-t border-zinc-800">
            <button
              class="w-full flex items-center gap-2 px-2.5 py-1.5 text-xs text-indigo-400 hover:text-indigo-300 hover:bg-indigo-500/10 rounded-lg transition-colors font-medium"
              onclick={handleImportFolder}
            >
              <FolderPlus class="w-3.5 h-3.5" />
              <span>+ Abrir Outra Pasta de Curso</span>
            </button>
          </div>
        </div>
      {/if}
    </div>
  </div>

  <!-- Center -->
  <button
    class="flex items-center gap-2.5 px-3.5 py-1 bg-zinc-900/90 hover:bg-zinc-800/90 border border-zinc-800/90 hover:border-zinc-700 rounded-lg text-xs text-zinc-400 hover:text-zinc-200 transition-all shadow-inner app-no-drag"
    onclick={() => onOpenCommandPalette?.()}
  >
    <Search class="w-3.5 h-3.5 text-indigo-400/80" />
    <span>Buscar aula ou material...</span>
    <kbd class="text-[10px] bg-zinc-800 border border-zinc-700/60 px-1.5 py-0.5 rounded font-mono text-zinc-400">Ctrl+K</kbd>
  </button>

  <!-- Right -->
  <div class="flex items-center gap-2 app-no-drag">
    <!-- MPC Status -->
    <div
      class="flex items-center gap-1.5 text-[11px] font-medium px-2.5 py-1 rounded-full border mr-1 {
        mpcConnected
          ? 'bg-emerald-500/10 border-emerald-500/25 text-emerald-400'
          : 'bg-zinc-900/80 border-zinc-800 text-zinc-500'
      }"
    >
      <div
        class="w-1.5 h-1.5 rounded-full transition-colors {mpcConnected ? 'bg-emerald-400 animate-pulse' : 'bg-zinc-600'}"
      ></div>
      <span>
        {mpcConnected ? 'MPC Conectado' : 'MPC Offline'}
      </span>
    </div>

    <!-- Settings Gear -->
    <button
      class="p-1.5 rounded-lg text-zinc-400 hover:text-zinc-200 hover:bg-zinc-800 transition-colors mr-1"
      title="Configurações"
      onclick={() => onOpenSettings?.()}
    >
      <Settings class="w-4 h-4" />
    </button>

    <!-- Window Controls (Frameless Modern Titlebar) -->
    <div class="flex items-center h-10 ml-1 border-l border-zinc-800/80">
      <button
        class="h-10 w-11 flex items-center justify-center text-zinc-400 hover:text-white hover:bg-zinc-800/80 transition-colors"
        title="Minimizar"
        onclick={handleMinimize}
      >
        <Minus class="w-3.5 h-3.5" />
      </button>
      <button
        class="h-10 w-11 flex items-center justify-center text-zinc-400 hover:text-white hover:bg-zinc-800/80 transition-colors"
        title="Maximizar / Restaurar"
        onclick={handleMaximize}
      >
        <Square class="w-3 h-3" />
      </button>
      <button
        class="h-10 w-11 flex items-center justify-center text-zinc-400 hover:text-white hover:bg-rose-600 transition-colors"
        title="Fechar (Minimizar para bandeja se ativo)"
        onclick={handleClose}
      >
        <X class="w-4 h-4" />
      </button>
    </div>
  </div>
</div>

<style>
  .app-drag {
    -webkit-app-region: drag;
  }
  .app-no-drag {
    -webkit-app-region: no-drag;
  }
</style>
