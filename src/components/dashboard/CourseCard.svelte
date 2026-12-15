<script lang="ts">
  import { tick } from 'svelte'
  import {
    BookOpen,
    Trash2,
    Folder,
    Pencil,
    Check,
    X,
    FolderOpen,
    Clock,
    Play,
    CheckCircle2
  } from 'lucide-svelte'
  import { useTimeFormat } from '../../composables/useTimeFormat'
  import { useCourseStore } from '../../stores/courseStore'
  import type { Course } from '@shared/types/course'

  interface Props {
    course: Course
    onOpen?: () => void
    onDelete?: () => void
  }

  let { course, onOpen, onDelete }: Props = $props()

  const courseStore = useCourseStore()
  const { msToTime } = useTimeFormat()

  let isEditing = $state(false)
  let editTitle = $state('')
  let inputRef = $state<HTMLInputElement | null>(null)
  let isSaving = $state(false)

  $effect(() => {
    if (!isEditing) {
      editTitle = course.cleanTitle
    }
  })

  let progress = $derived(
    course.totalLessonsCount > 0
      ? Math.round((course.completedLessonsCount / course.totalLessonsCount) * 100)
      : 0
  )

  function startEditing() {
    editTitle = course.cleanTitle
    isEditing = true
    tick().then(() => {
      inputRef?.focus()
      inputRef?.select()
    })
  }

  async function saveRename() {
    const trimmed = editTitle.trim()
    if (!trimmed || trimmed === course.cleanTitle) {
      isEditing = false
      return
    }
    isSaving = true
    try {
      await courseStore.renameCourse(course.id, trimmed)
    } finally {
      isSaving = false
      isEditing = false
    }
  }

  function cancelRename() {
    editTitle = course.cleanTitle
    isEditing = false
  }

  function handleDelete() {
    if (
      confirm(
        `Deseja remover o curso "${course.cleanTitle}" do Nada Republicano Player? (Os arquivos no disco não serão apagados)`
      )
    ) {
      onDelete?.()
    }
  }

  function handleOpenExplorer() {
    window.api.openInExplorer(course.rootPath)
  }
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div
  class="group relative rounded-2xl border border-zinc-800/80 bg-zinc-900/70 hover:bg-zinc-850/90 hover:border-zinc-700 transition-all duration-200 p-5 flex flex-col justify-between shadow-sm hover:shadow-xl hover:shadow-indigo-500/5 select-none cursor-pointer backdrop-blur-sm overflow-hidden hover:-translate-y-0.5"
  onclick={() => {
    if (!isEditing) onOpen?.()
  }}
>
  <!-- Top subtle accent line -->
  <div
    class="absolute top-0 left-0 right-0 h-1 transition-opacity duration-300 opacity-60 group-hover:opacity-100 {progress === 100
      ? 'bg-gradient-to-r from-emerald-500 to-teal-400'
      : progress > 0
      ? 'bg-gradient-to-r from-indigo-500 to-indigo-400'
      : 'bg-zinc-800'}"
  ></div>

  <div>
    <!-- Top header with icon, status badge, and hover actions -->
    <div class="flex items-start justify-between gap-2 mb-3.5 pt-0.5">
      <div
        class="p-2.5 rounded-xl transition-all {progress === 100
          ? 'bg-emerald-500/10 text-emerald-400 border border-emerald-500/20'
          : 'bg-indigo-500/10 text-indigo-400 border border-indigo-500/20 group-hover:bg-indigo-500/20 group-hover:text-indigo-300'}"
      >
        {#if progress === 100}
          <CheckCircle2 class="w-5 h-5" />
        {:else}
          <BookOpen class="w-5 h-5" />
        {/if}
      </div>

      <!-- Action buttons & status pill -->
      <div class="flex items-center gap-1.5">
        <!-- Status Pill -->
        {#if progress === 100}
          <span
            class="px-2 py-0.5 rounded-full text-[10px] font-bold bg-emerald-500/15 text-emerald-400 border border-emerald-500/30 uppercase tracking-wider"
          >
            Concluído
          </span>
        {:else if progress > 0}
          <span
            class="px-2 py-0.5 rounded-full text-[10px] font-semibold bg-indigo-500/15 text-indigo-300 border border-indigo-500/25 font-mono"
          >
            {progress}%
          </span>
        {/if}

        <div class="flex items-center gap-0.5 opacity-60 group-hover:opacity-100 transition-opacity ml-1">
          {#if !isEditing}
            <button
              class="p-1.5 text-zinc-400 hover:text-indigo-300 hover:bg-zinc-800 rounded-lg transition-colors"
              title="Renomear curso"
              onclick={(e) => {
                e.stopPropagation()
                startEditing()
              }}
            >
              <Pencil class="w-3.5 h-3.5" />
            </button>
          {/if}

          <button
            class="p-1.5 text-zinc-400 hover:text-white hover:bg-zinc-800 rounded-lg transition-colors"
            title="Mostrar pasta no Explorer"
            onclick={(e) => {
              e.stopPropagation()
              handleOpenExplorer()
            }}
          >
            <FolderOpen class="w-3.5 h-3.5" />
          </button>

          <button
            class="p-1.5 text-zinc-500 hover:text-red-400 hover:bg-red-500/10 rounded-lg transition-colors"
            title="Remover curso da biblioteca"
            onclick={(e) => {
              e.stopPropagation()
              handleDelete()
            }}
          >
            <Trash2 class="w-3.5 h-3.5" />
          </button>
        </div>
      </div>
    </div>

    <!-- Course Title or Inline Edit Input -->
    {#if isEditing}
      <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
      <div class="mb-3" onclick={(e) => e.stopPropagation()}>
        <div class="flex items-center gap-1.5">
          <input
            bind:this={inputRef}
            bind:value={editTitle}
            type="text"
            class="flex-1 bg-zinc-950 border border-indigo-500 rounded-lg px-2.5 py-1 text-sm font-semibold text-white focus:outline-none focus:ring-1 focus:ring-indigo-500"
            disabled={isSaving}
            onkeydown={(e) => {
              if (e.key === 'Enter') {
                e.preventDefault()
                saveRename()
              } else if (e.key === 'Escape') {
                e.preventDefault()
                cancelRename()
              }
            }}
          />
          <button
            class="p-1.5 bg-emerald-600 hover:bg-emerald-500 text-white rounded-lg transition-colors shrink-0"
            title="Salvar nome"
            disabled={isSaving}
            onclick={saveRename}
          >
            <Check class="w-3.5 h-3.5" />
          </button>
          <button
            class="p-1.5 bg-zinc-800 hover:bg-zinc-700 text-zinc-300 rounded-lg transition-colors shrink-0"
            title="Cancelar"
            disabled={isSaving}
            onclick={cancelRename}
          >
            <X class="w-3.5 h-3.5" />
          </button>
        </div>
        <p class="text-[10px] text-zinc-500 mt-1">Enter para salvar • Esc para cancelar</p>
      </div>
    {:else}
      <div class="mb-2">
        <h3
          class="text-base font-bold text-zinc-100 group-hover:text-white line-clamp-2 leading-snug tracking-tight transition-colors"
          title={course.cleanTitle}
        >
          {course.cleanTitle}
        </h3>
      </div>
    {/if}

    <!-- Folder Path Preview (Click to open Explorer) -->
    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
    <div
      class="flex items-center gap-1 text-[11px] text-zinc-500 font-mono truncate mb-3.5 hover:text-zinc-300 transition-colors"
      title={`Abrir no Windows Explorer: ${course.rootPath}`}
      onclick={(e) => {
        e.stopPropagation()
        handleOpenExplorer()
      }}
    >
      <Folder class="w-3 h-3 text-zinc-600 shrink-0" />
      <span class="truncate">{course.rootPath}</span>
    </div>

    <!-- Course Metadata Badges -->
    <div class="flex flex-wrap items-center gap-x-2.5 gap-y-1 text-xs text-zinc-400 mb-4">
      <span class="px-2 py-0.5 rounded-md bg-zinc-800/80 border border-zinc-700/40 text-[11px] font-medium text-zinc-300">
        {course.modules.length} {course.modules.length === 1 ? 'módulo' : 'módulos'}
      </span>
      <span class="px-2 py-0.5 rounded-md bg-zinc-800/80 border border-zinc-700/40 text-[11px] font-medium text-zinc-300">
        {course.completedLessonsCount}/{course.totalLessonsCount} aulas
      </span>
      {#if course.totalDurationMs}
        <span class="flex items-center gap-1 text-[11px] text-zinc-400 font-mono">
          <Clock class="w-3 h-3 text-zinc-500" />
          {msToTime(course.totalDurationMs)}
        </span>
      {/if}
    </div>
  </div>

  <!-- Bottom: Progress bar & Quick Access -->
  <div class="pt-3 border-t border-zinc-800/80">
    <div class="flex items-center justify-between text-xs mb-1.5 font-medium">
      <span class={progress === 100 ? 'text-emerald-400 font-semibold' : 'text-zinc-400'}>
        {progress === 100 ? '✓ Completo' : progress > 0 ? 'Em andamento' : 'Não iniciado'}
      </span>
      <span class="font-mono {progress === 100 ? 'text-emerald-400 font-bold' : 'text-zinc-300'}">
        {progress}%
      </span>
    </div>

    <div class="h-1.5 bg-zinc-800 rounded-full overflow-hidden">
      <div
        class="h-full rounded-full transition-all duration-300 {progress === 100
          ? 'bg-emerald-500'
          : 'bg-gradient-to-r from-indigo-500 to-indigo-400'}"
        style="width: {progress}%"
      ></div>
    </div>
  </div>
</div>
