<script lang="ts">
  import { onMount } from 'svelte'
  import { listen, type UnlistenFn } from '@tauri-apps/api/event'
  import {
    Play,
    Pause,
    Pin,
    LayoutPanelLeft,
    Camera,
    Code,
    FolderOpen,
    SkipForward,
    Tv,
    ArrowLeft,
    FolderSync,
    CheckCircle2,
    AlertTriangle,
    History,
    ChevronDown
  } from 'lucide-svelte'
  import { fade } from 'svelte/transition'
  import { useMpcStore } from '../../stores/mpcStore'
  import { useCourseStore } from '../../stores/courseStore'
  import { useMpcControls } from '../../composables/useMpcControls'
  import type { Course, Lesson } from '@shared/types/course'

  interface Props {
    course: Course
    lesson: Lesson | null
    onSnapAssist?: () => void
    onOpenVscode?: () => void
    onOpenExplorer?: () => void
  }

  let { course, lesson, onSnapAssist, onOpenVscode, onOpenExplorer }: Props = $props()

  const mpcStore = useMpcStore()
  const courseStore = useCourseStore()
  const mpc = useMpcControls()

  let showRecent = $state(false)
  let toast = $state<string | null>(null)
  let toastType = $state<'success' | 'error'>('success')
  let isCapturing = $state(false)
  let toastTimer: ReturnType<typeof setTimeout> | null = null

  function showNotification(msg: string, type: 'success' | 'error' = 'success') {
    toast = msg
    toastType = type
    if (toastTimer) clearTimeout(toastTimer)
    toastTimer = setTimeout(() => {
      toast = null
    }, 2600)
  }

  async function handleCopyFrameSnapshot() {
    if (isCapturing) return
    isCapturing = true
    try {
      const res = await window.api.mpcSnapshotToClipboard()
      if (!res || res.success !== false) {
        showNotification('Print do frame copiado para a área de transferência!', 'success')
      } else {
        showNotification(res.error || 'Não foi possível capturar o frame do MPC.', 'error')
      }
    } catch {
      showNotification('Falha ao comunicar com o MPC para obter o frame.', 'error')
    } finally {
      setTimeout(() => {
        isCapturing = false
      }, 400)
    }
  }

  onMount(() => {
    let unlistenTrigger: UnlistenFn | null = null
    let unlistenResult: UnlistenFn | null = null

    listen('shortcut:snapshot-trigger', () => {
      if (courseStore.playerMode === 'mpc') {
        handleCopyFrameSnapshot()
      }
    }).then((fn) => {
      unlistenTrigger = fn
    })

    listen<{ success?: boolean; error?: string }>('shortcut:snapshot-result', (event) => {
      if (event.payload?.success) {
        showNotification('Print do frame copiado para a área de transferência!', 'success')
      } else {
        showNotification(event.payload?.error || 'Não foi possível capturar o frame do MPC.', 'error')
      }
    }).then((fn) => {
      unlistenResult = fn
    })

    const onKeyDown = (e: KeyboardEvent) => {
      const isQuickShot = e.code === 'F9' || (e.altKey && e.code === 'KeyS')
      if (isQuickShot && courseStore.playerMode === 'mpc') {
        e.preventDefault()
        handleCopyFrameSnapshot()
      }
    }
    const onClickOutside = (e: MouseEvent) => {
      if (showRecent && !(e.target as HTMLElement).closest('.recent-topbar-dropdown')) {
        showRecent = false
      }
    }
    window.addEventListener('keydown', onKeyDown)
    window.addEventListener('click', onClickOutside)
    return () => {
      if (unlistenTrigger) unlistenTrigger()
      if (unlistenResult) unlistenResult()
      window.removeEventListener('keydown', onKeyDown)
      window.removeEventListener('click', onClickOutside)
      if (toastTimer) clearTimeout(toastTimer)
    }
  })

  async function handleSelectRecentCourse(id: string) {
    showRecent = false
    await courseStore.openCourse(id, false)
  }

  async function handleChangeFolder() {
    const folderPath = await window.api.selectFolder()
    if (folderPath) {
      const newCourse = await courseStore.importCourse(folderPath)
      if (newCourse) {
        await courseStore.openCourse(newCourse.id, false)
        showNotification('Pasta do curso alterada com sucesso!')
      }
    }
  }

  async function handleSeekBar(e: MouseEvent) {
    const bar = e.currentTarget as HTMLElement
    const rect = bar.getBoundingClientRect()
    const ratio = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width))
    const posMs = Math.round(ratio * (mpcStore.state.durationMs || 1))
    if (mpcStore.isConnected) {
      await mpc.seek(posMs)
    }
  }

  async function setSpeed(targetRate: number) {
    if (mpcStore.isConnected) {
      await mpc.speedNormal()
      const currentRate = 1.0
      const diff = Math.round((targetRate - currentRate) * 10)
      for (let i = 0; i < Math.abs(diff); i++) {
        if (diff > 0) {
          await mpc.speedUp()
        } else {
          await mpc.speedDown()
        }
      }
    }
  }

  function watchInMpc() {
    if (!lesson) return
    courseStore.playInMpc()
    showNotification('Iniciando MPC...')
  }
</script>

<div class="flex items-center gap-2.5 px-4 py-2 bg-zinc-900/90 backdrop-blur-md border-b border-zinc-800/90 shrink-0 select-none relative">
  <!-- Back to Dashboard -->
  <button
    class="flex items-center gap-1.5 px-2.5 py-1.5 rounded-lg text-xs font-medium text-zinc-400 hover:text-white hover:bg-zinc-800/80 transition-colors"
    title="Voltar para a lista de cursos"
    onclick={() => courseStore.goToDashboard()}
  >
    <ArrowLeft class="w-4 h-4" />
    <span>Voltar</span>
  </button>

  <!-- Mudar Pasta do Curso -->
  <button
    class="flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-xs font-semibold bg-zinc-800/90 hover:bg-zinc-700/90 text-indigo-400 hover:text-indigo-300 border border-zinc-700/70 transition-all shadow-sm"
    title="Selecionar outra pasta de curso no disco"
    onclick={handleChangeFolder}
  >
    <FolderSync class="w-3.5 h-3.5" />
    <span>Mudar Pasta</span>
  </button>

  <!-- Recent Courses Selector Dropdown -->
  <div class="relative recent-topbar-dropdown">
    <button
      class="flex items-center gap-1 px-2.5 py-1.5 rounded-lg text-xs font-medium text-zinc-400 hover:text-zinc-200 hover:bg-zinc-800 transition-colors"
      title="Alternar para outro curso recente"
      onclick={() => (showRecent = !showRecent)}
    >
      <History class="w-3.5 h-3.5 text-zinc-400" />
      <span>Recentes</span>
      <ChevronDown class="w-3 h-3 text-zinc-500" />
    </button>

    {#if showRecent}
      <div
        class="absolute top-full left-0 mt-1 w-64 bg-zinc-900 border border-zinc-800 rounded-xl shadow-2xl py-1 z-50 overflow-hidden"
      >
        <div class="px-3 py-1 text-[10px] font-semibold uppercase text-zinc-500 border-b border-zinc-800">
          Cursos Recentes
        </div>
        <div class="max-h-56 overflow-y-auto divide-y divide-zinc-800/40">
          {#each courseStore.recentCourses as rec (rec.id)}
            <button
              class="w-full text-left px-3 py-2 hover:bg-zinc-800/80 text-xs flex flex-col gap-0.5 {rec.id === course.id ? 'bg-indigo-600/10 text-indigo-400' : 'text-zinc-300'}"
              onclick={() => handleSelectRecentCourse(rec.id)}
            >
              <span class="font-medium truncate">{rec.title}</span>
              <span class="text-[10px] text-zinc-500 font-mono truncate">{rec.rootPath}</span>
            </button>
          {/each}
        </div>
      </div>
    {/if}
  </div>

  <div class="w-px h-5 bg-zinc-800"></div>

  <!-- MPC Controls (if MPC is connected) -->
  {#if mpcStore.isConnected}
    <div class="flex items-center gap-2">
      <button
        class="p-1.5 rounded-lg text-zinc-300 hover:text-white hover:bg-zinc-800 transition-colors"
        title={mpcStore.isPlaying ? 'Pausar MPC' : 'Reproduzir MPC'}
        onclick={() => mpc.playPause()}
      >
        {#if mpcStore.isPlaying}
          <Pause class="w-4 h-4 fill-current" />
        {:else}
          <Play class="w-4 h-4 fill-current" />
        {/if}
      </button>

      <span class="text-xs text-zinc-400 font-mono min-w-[95px] text-center">
        {mpcStore.state.positionFormatted} / {mpcStore.state.durationFormatted}
      </span>

      <!-- Seek Bar -->
      <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
      <div
        class="w-32 h-2 bg-zinc-800 rounded-full cursor-pointer group relative overflow-hidden"
        title="Seek no MPC"
        onclick={handleSeekBar}
      >
        <div
          class="h-full bg-emerald-500 rounded-full transition-all duration-150"
          style="width: {mpcStore.progressPercent}%"
        ></div>
      </div>

      <!-- Speed pills -->
      <div class="flex items-center gap-0.5 bg-zinc-800/60 p-0.5 rounded-lg border border-zinc-700/50">
        {#each [1, 1.25, 1.5, 2] as speed (speed)}
          <button
            class="px-1.5 py-0.5 text-[10px] font-mono rounded transition-colors {
              Math.abs(mpcStore.state.playbackRate - speed) < 0.05
                ? 'bg-emerald-600 text-white font-medium'
                : 'text-zinc-400 hover:text-zinc-200'
            }"
            onclick={() => setSpeed(speed)}
          >
            {speed}x
          </button>
        {/each}
      </div>

      <button
        class="p-1.5 rounded-lg text-zinc-400 hover:text-white hover:bg-zinc-800 transition-colors"
        title="Always on Top no MPC"
        onclick={() => mpc.toggleAlwaysOnTop()}
      >
        <Pin class="w-3.5 h-3.5" />
      </button>

      <button
        class="p-1.5 rounded-lg text-zinc-400 hover:text-white hover:bg-zinc-800 transition-colors"
        title="Snap Assist (Lado a lado com MPC)"
        onclick={() => onSnapAssist?.()}
      >
        <LayoutPanelLeft class="w-3.5 h-3.5" />
      </button>

      <!-- Snapshot / Print do frame para Área de Transferência -->
      <button
        class="p-1.5 rounded-lg transition-colors relative {isCapturing ? 'text-emerald-400 bg-emerald-500/20' : 'text-zinc-400 hover:text-emerald-400 hover:bg-zinc-800'}"
        title="Tirar print do frame e copiar para a área de transferência (F9 ou Alt+S global)"
        disabled={isCapturing}
        onclick={handleCopyFrameSnapshot}
      >
        <Camera class="w-3.5 h-3.5" />
      </button>
    </div>
  {/if}

  <div class="flex-1"></div>

  <!-- Actions Right -->
  <div class="flex items-center gap-2">
    <!-- Assistir no MPC -->
    <button
      class="flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-xs font-semibold bg-indigo-600 hover:bg-indigo-500 text-white transition-all shadow-sm"
      title="Abrir a aula atual no player externo MPC-HC"
      onclick={watchInMpc}
    >
      <Tv class="w-3.5 h-3.5" />
      <span>Abrir no MPC</span>
    </button>

    <!-- Abrir no VS Code -->
    <button
      class="p-1.5 rounded-lg text-zinc-400 hover:text-blue-400 hover:bg-zinc-800 transition-colors"
      title="Abrir pasta no VS Code"
      onclick={() => onOpenVscode?.()}
    >
      <Code class="w-4 h-4" />
    </button>

    <!-- Mostrar no Explorer -->
    <button
      class="p-1.5 rounded-lg text-zinc-400 hover:text-amber-400 hover:bg-zinc-800 transition-colors"
      title="Mostrar pasta no Windows Explorer"
      onclick={() => onOpenExplorer?.()}
    >
      <FolderOpen class="w-4 h-4" />
    </button>

    <div class="w-px h-5 bg-zinc-800 mx-1"></div>

    <!-- Next Lesson -->
    <button
      class="flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-xs font-medium bg-zinc-800 hover:bg-zinc-700 text-zinc-200 hover:text-white border border-zinc-700/60 transition-colors"
      title="Avançar para Próxima Aula"
      onclick={() => courseStore.playNextLesson()}
    >
      <span>Próxima</span>
      <SkipForward class="w-3.5 h-3.5 text-emerald-400" />
    </button>
  </div>

  <!-- Toast Notification -->
  {#if toast}
    <div
      transition:fade={{ duration: 200 }}
      class="absolute right-4 top-12 px-3.5 py-2 text-white text-xs font-medium rounded-xl shadow-2xl border z-30 flex items-center gap-2 backdrop-blur-md {
        toastType === 'error'
          ? 'bg-rose-950/95 border-rose-500/40 text-rose-100'
          : 'bg-zinc-900/95 border-indigo-500/40 text-zinc-100'
      }"
    >
      {#if toastType === 'error'}
        <AlertTriangle class="w-3.5 h-3.5 text-rose-400 shrink-0" />
      {:else}
        <CheckCircle2 class="w-3.5 h-3.5 text-emerald-400 shrink-0" />
      {/if}
      <span>{toast}</span>
    </div>
  {/if}
</div>
