<script lang="ts">
  import { onMount } from 'svelte'
  import { Play, Clock, Video, BookOpen, Sparkles, Pencil, Check, X, FolderOpen } from 'lucide-svelte'
  import { useTimeFormat } from '../../composables/useTimeFormat'
  import { useCourseStore } from '../../stores/courseStore'
  import type { Course, Lesson, Module } from '@shared/types/course'

  interface Props {
    onResume?: (courseId: string, lessonId?: string, autoPlay?: boolean) => void
  }

  let { onResume }: Props = $props()

  const { msToTime } = useTimeFormat()
  const courseStore = useCourseStore()

  let isEditing = $state(false)
  let editTitle = $state('')
  let isSaving = $state(false)

  let lastData = $state<{ course: Course; lessonId?: string; positionMs?: number } | null>(() => {
    try {
      const cached = localStorage.getItem('nada_cached_hero_data')
      return cached ? JSON.parse(cached) : null
    } catch {
      return null
    }
  })

  onMount(async () => {
    try {
      const fresh = await window.api.getLastCourse()
      if (fresh) {
        lastData = fresh
        try {
          localStorage.setItem('nada_cached_hero_data', JSON.stringify(fresh))
        } catch {}
      }
    } catch {
      // None
    }
  })

  function findLessonRecursive(modules: Module[], lessonId: string): Lesson | null {
    for (const mod of modules) {
      if (mod.lessons) {
        const found = mod.lessons.find((l) => l.id === lessonId)
        if (found) return found
      }
      if (mod.subModules && mod.subModules.length > 0) {
        const sub = findLessonRecursive(mod.subModules, lessonId)
        if (sub) return sub
      }
    }
    return null
  }

  function getLastLesson(): Lesson | null {
    if (!lastData?.course) return null
    const targetId = lastData.lessonId || lastData.course.lastLessonId
    if (!targetId) return null
    return findLessonRecursive(lastData.course.modules, targetId)
  }

  function handleResume(autoPlay = true) {
    if (!lastData?.course) return
    const lesson = getLastLesson()
    onResume?.(lastData.course.id, lesson?.id || lastData.lessonId, autoPlay)
  }

  function startEditing() {
    if (!lastData?.course) return
    editTitle = lastData.course.cleanTitle
    isEditing = true
  }

  async function saveRename() {
    if (!lastData?.course) return
    const trimmed = editTitle.trim()
    if (!trimmed || trimmed === lastData.course.cleanTitle) {
      isEditing = false
      return
    }
    isSaving = true
    try {
      await courseStore.renameCourse(lastData.course.id, trimmed)
      lastData.course.title = trimmed
      lastData.course.cleanTitle = trimmed
      try {
        localStorage.setItem('nada_cached_hero_data', JSON.stringify(lastData))
      } catch {}
    } finally {
      isSaving = false
      isEditing = false
    }
  }

  function cancelRename() {
    isEditing = false
  }

  let progressPercent = $derived.by(() => {
    if (!lastData?.course || lastData.course.totalLessonsCount === 0) return 0
    return Math.round((lastData.course.completedLessonsCount / lastData.course.totalLessonsCount) * 100)
  })
</script>

{#if lastData?.course}
  <div
    class="relative overflow-hidden rounded-2xl border border-indigo-500/30 bg-gradient-to-br from-indigo-950/60 via-zinc-900/90 to-zinc-900 p-6 md:p-7 shadow-2xl transition-all"
  >
    <!-- Background subtle ambient glow -->
    <div class="absolute -right-16 -top-16 w-64 h-64 bg-indigo-500/10 rounded-full blur-3xl pointer-events-none"></div>
    <div class="absolute -left-16 -bottom-16 w-64 h-64 bg-emerald-500/5 rounded-full blur-3xl pointer-events-none"></div>

    <div class="relative z-10 flex flex-col justify-between gap-5">
      <div class="flex flex-col md:flex-row md:items-center justify-between gap-3">
        <!-- Top badge -->
        <div class="inline-flex items-center gap-2 px-3 py-1 rounded-full bg-indigo-500/15 border border-indigo-500/30 w-fit">
          <span class="w-2 h-2 rounded-full bg-emerald-400 animate-pulse"></span>
          <span class="text-[11px] font-bold text-indigo-300 uppercase tracking-wider flex items-center gap-1">
            <Sparkles class="w-3 h-3 text-indigo-400" />
            Continuar de onde parou
          </span>
        </div>

        <!-- Progress pill -->
        <div class="flex items-center gap-2 text-xs text-zinc-400 font-medium">
          <Clock class="w-3.5 h-3.5 text-zinc-400 shrink-0" />
          <span>{lastData.course.completedLessonsCount} de {lastData.course.totalLessonsCount} aulas concluídas</span>
          <span class="text-indigo-400 font-mono font-semibold">
            ({progressPercent}%)
          </span>
        </div>
      </div>

      <!-- Main Course info -->
      <div>
        {#if isEditing}
          <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
          <div class="mb-2 max-w-xl" onclick={(e) => e.stopPropagation()}>
            <div class="flex items-center gap-2">
              <input
                bind:value={editTitle}
                type="text"
                class="flex-1 bg-zinc-950 border border-indigo-500 rounded-xl px-3 py-1.5 text-base md:text-lg font-bold text-white focus:outline-none focus:ring-2 focus:ring-indigo-500 shadow-inner"
                disabled={isSaving}
                onkeydown={(e) => {
                  if (e.key === 'Enter') saveRename()
                  if (e.key === 'Escape') cancelRename()
                }}
              />
              <button
                class="p-2 bg-emerald-600 hover:bg-emerald-500 text-white rounded-xl transition-colors shrink-0 shadow-sm"
                title="Salvar nome"
                disabled={isSaving}
                onclick={saveRename}
              >
                <Check class="w-4 h-4" />
              </button>
              <button
                class="p-2 bg-zinc-800 hover:bg-zinc-700 text-zinc-300 rounded-xl transition-colors shrink-0"
                title="Cancelar"
                disabled={isSaving}
                onclick={cancelRename}
              >
                <X class="w-4 h-4" />
              </button>
            </div>
            <p class="text-[11px] text-zinc-400 mt-1">Enter para salvar • Esc para cancelar</p>
          </div>
        {:else}
          <div class="flex items-center gap-2.5 group/hero">
            <h2 class="text-xl md:text-2xl font-extrabold text-white tracking-tight leading-snug line-clamp-1" title={lastData.course.cleanTitle}>
              {lastData.course.cleanTitle}
            </h2>
            <button
              class="p-1.5 rounded-lg text-zinc-400 hover:text-indigo-300 hover:bg-zinc-800/80 opacity-0 group-hover/hero:opacity-100 transition-all shrink-0"
              title="Renomear curso"
              onclick={startEditing}
            >
              <Pencil class="w-4 h-4" />
            </button>
          </div>
        {/if}

        <!-- Last lesson target card -->
        {#if getLastLesson()}
          <div
            class="mt-2.5 inline-flex items-center gap-2.5 px-3 py-1.5 rounded-lg bg-zinc-800/80 border border-zinc-700/60 text-xs text-zinc-300 max-w-full"
          >
            <Video class="w-3.5 h-3.5 text-indigo-400 shrink-0" />
            <span class="text-zinc-400">Última aula:</span>
            <span class="font-semibold text-zinc-100 truncate">{getLastLesson()?.cleanTitle}</span>
            {#if lastData.positionMs && lastData.positionMs > 1000}
              <span class="text-indigo-300 font-mono text-[11px] shrink-0">
                • Parou aos {msToTime(lastData.positionMs)}
              </span>
            {/if}
          </div>
        {/if}
      </div>

      <!-- Action buttons & Progress bar -->
      <div class="space-y-4 pt-1">
        <div class="flex flex-wrap items-center gap-3">
          <!-- Primary: Retomar Aula (respeita modo escolhido: MPC ou Player Web) -->
          <button
            class="inline-flex items-center gap-2.5 px-5 py-2.5 bg-indigo-600 hover:bg-indigo-500 active:scale-95 text-white text-xs md:text-sm font-bold rounded-xl transition-all shadow-lg shadow-indigo-600/30 hover:shadow-indigo-500/40"
            onclick={() => handleResume(true)}
          >
            <Play class="w-4 h-4 fill-current shrink-0" />
            <span>{courseStore.playerMode === 'embedded' ? 'Retomar no Player Web' : 'Retomar Aula no MPC'}</span>
            {#if lastData.positionMs && lastData.positionMs > 1000}
              <span class="text-indigo-200 font-mono text-xs font-normal">
                ({msToTime(lastData.positionMs)})
              </span>
            {/if}
          </button>

          <!-- Secondary: Abrir no Workspace -->
          <button
            class="inline-flex items-center gap-2 px-4 py-2.5 bg-zinc-800/90 hover:bg-zinc-750 active:scale-95 text-zinc-200 hover:text-white text-xs md:text-sm font-semibold rounded-xl border border-zinc-700/70 transition-all shadow-sm"
            onclick={() => handleResume(false)}
          >
            <BookOpen class="w-4 h-4 text-zinc-400 shrink-0" />
            <span>Ver Conteúdo do Curso</span>
          </button>

          <!-- Explorer shortcut -->
          <button
            class="inline-flex items-center gap-2 px-3 py-2.5 bg-zinc-800/60 hover:bg-zinc-750 active:scale-95 text-zinc-400 hover:text-white text-xs md:text-sm font-medium rounded-xl border border-zinc-700/50 transition-all shadow-sm"
            title="Abrir pasta no Windows Explorer"
            onclick={() => window.api.openInExplorer(lastData!.course.rootPath)}
          >
            <FolderOpen class="w-4 h-4 shrink-0" />
            <span class="hidden sm:inline">Explorer</span>
          </button>
        </div>

        <!-- Smooth progress bar -->
        <div class="h-2 bg-zinc-800/90 rounded-full overflow-hidden p-0.5 border border-zinc-700/40">
          <div
            class="h-full bg-gradient-to-r from-indigo-500 via-indigo-400 to-emerald-400 rounded-full transition-all duration-700 shadow-sm"
            style="width: {progressPercent}%"
          ></div>
        </div>
      </div>
    </div>
  </div>
{/if}
