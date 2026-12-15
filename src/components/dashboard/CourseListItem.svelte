<script lang="ts">
  import { tick } from 'svelte'
  import {
    BookOpen,
    Folder,
    Clock,
    FolderOpen,
    Pencil,
    Trash2,
    Check,
    X,
    ChevronRight,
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
  class="group flex flex-col sm:flex-row sm:items-center justify-between gap-3 px-4 py-3 rounded-xl border border-zinc-800/80 bg-zinc-900/60 hover:bg-zinc-850 hover:border-zinc-700/80 transition-all select-none cursor-pointer shadow-sm hover:shadow-md"
  onclick={() => {
    if (!isEditing) onOpen?.()
  }}
>
  <!-- Left Column: Icon + Course Title + Path -->
  <div class="flex items-center gap-3 min-w-0 flex-1">
    <div
      class="p-2 rounded-lg shrink-0 transition-colors {progress === 100
        ? 'bg-emerald-500/10 text-emerald-400 border border-emerald-500/20'
        : 'bg-indigo-500/10 text-indigo-400 border border-indigo-500/20 group-hover:bg-indigo-500/20'}"
    >
      {#if progress === 100}
        <CheckCircle2 class="w-4 h-4" />
      {:else}
        <BookOpen class="w-4 h-4" />
      {/if}
    </div>

    <div class="min-w-0 flex-1">
      {#if isEditing}
        <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
        <div class="flex items-center gap-1.5" onclick={(e) => e.stopPropagation()}>
          <input
            bind:this={inputRef}
            bind:value={editTitle}
            type="text"
            class="flex-1 max-w-sm bg-zinc-950 border border-indigo-500 rounded-lg px-2.5 py-1 text-xs font-semibold text-white focus:outline-none focus:ring-1 focus:ring-indigo-500"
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
            class="p-1 bg-emerald-600 hover:bg-emerald-500 text-white rounded-md transition-colors shrink-0"
            title="Salvar"
            disabled={isSaving}
            onclick={saveRename}
          >
            <Check class="w-3.5 h-3.5" />
          </button>
          <button
            class="p-1 bg-zinc-800 hover:bg-zinc-700 text-zinc-300 rounded-md transition-colors shrink-0"
            title="Cancelar"
            disabled={isSaving}
            onclick={cancelRename}
          >
            <X class="w-3.5 h-3.5" />
          </button>
        </div>
      {:else}
        <div class="flex items-center gap-2">
          <h3
            class="text-sm font-semibold text-zinc-100 group-hover:text-white transition-colors truncate"
            title={course.cleanTitle}
          >
            {course.cleanTitle}
          </h3>
          {#if progress === 100}
            <span
              class="px-1.5 py-0.2 rounded text-[10px] font-bold bg-emerald-500/15 text-emerald-400 border border-emerald-500/30 uppercase tracking-wider shrink-0"
            >
              Concluído
            </span>
          {/if}
        </div>
      {/if}

      <!-- Folder Path -->
      <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
      <div
        class="flex items-center gap-1 text-[11px] text-zinc-500 font-mono truncate hover:text-zinc-300 transition-colors mt-0.5"
        title={`Abrir no Explorer: ${course.rootPath}`}
        onclick={(e) => {
          e.stopPropagation()
          handleOpenExplorer()
        }}
      >
        <Folder class="w-3 h-3 shrink-0 text-zinc-600" />
        <span class="truncate">{course.rootPath}</span>
      </div>
    </div>
  </div>

  <!-- Center Column: Metadata + Progress -->
  <div class="flex items-center gap-5 shrink-0 sm:px-2">
    <!-- Lessons & Modules count -->
    <div class="hidden md:flex flex-col text-right text-[11px] text-zinc-400 font-medium">
      <span>{course.completedLessonsCount}/{course.totalLessonsCount} aulas</span>
      <span class="text-zinc-500 text-[10px]">
        {course.modules.length} {course.modules.length === 1 ? 'módulo' : 'módulos'}
      </span>
    </div>

    <!-- Duration -->
    {#if course.totalDurationMs}
      <div class="hidden lg:flex items-center gap-1 text-[11px] text-zinc-400 font-mono">
        <Clock class="w-3 h-3 text-zinc-500" />
        {msToTime(course.totalDurationMs)}
      </div>
    {/if}

    <!-- Progress Bar -->
    <div class="flex items-center gap-2.5 w-32 sm:w-36">
      <div class="flex-1 h-1.5 bg-zinc-800 rounded-full overflow-hidden">
        <div
          class="h-full rounded-full transition-all duration-300 {progress === 100
            ? 'bg-emerald-500'
            : 'bg-gradient-to-r from-indigo-500 to-indigo-400'}"
          style="width: {progress}%"
        ></div>
      </div>
      <span
        class="text-xs font-mono font-semibold w-8 text-right {progress === 100
          ? 'text-emerald-400'
          : 'text-zinc-400'}"
      >
        {progress}%
      </span>
    </div>
  </div>

  <!-- Right Column: Action Buttons -->
  <div class="flex items-center gap-1 shrink-0 justify-end">
    {#if !isEditing}
      <button
        class="p-1.5 rounded-lg text-zinc-400 hover:text-indigo-300 hover:bg-zinc-800 opacity-60 group-hover:opacity-100 transition-all"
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
      class="p-1.5 rounded-lg text-zinc-400 hover:text-white hover:bg-zinc-800 opacity-60 group-hover:opacity-100 transition-all"
      title="Mostrar pasta no Windows Explorer"
      onclick={(e) => {
        e.stopPropagation()
        handleOpenExplorer()
      }}
    >
      <FolderOpen class="w-3.5 h-3.5" />
    </button>

    <button
      class="p-1.5 rounded-lg text-zinc-500 hover:text-red-400 hover:bg-red-500/10 opacity-60 group-hover:opacity-100 transition-all"
      title="Remover curso da biblioteca"
      onclick={(e) => {
        e.stopPropagation()
        handleDelete()
      }}
    >
      <Trash2 class="w-3.5 h-3.5" />
    </button>

    <button
      class="inline-flex items-center gap-1 ml-1 px-3 py-1.5 rounded-lg bg-zinc-800/80 hover:bg-indigo-600 text-zinc-300 hover:text-white text-xs font-semibold border border-zinc-700/60 hover:border-indigo-500 transition-all active:scale-95"
      onclick={(e) => {
        e.stopPropagation()
        onOpen?.()
      }}
    >
      <span>Acessar</span>
      <ChevronRight class="w-3 h-3 text-zinc-400 group-hover:text-white" />
    </button>
  </div>
</div>

