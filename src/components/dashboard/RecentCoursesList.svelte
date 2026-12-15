<script lang="ts">
  import { Folder, Clock, BookOpen, FolderOpen, Trash2, History, Pencil, Check, X, ChevronRight } from 'lucide-svelte'
  import { useCourseStore } from '../../stores/courseStore'
  import type { CourseListEntry } from '@shared/types/course'

  interface Props {
    onOpenCourse?: (courseId: string, autoPlay: boolean) => void
  }

  let { onOpenCourse }: Props = $props()

  const courseStore = useCourseStore()

  let editingCourseId = $state<string | null>(null)
  let editTitle = $state('')
  let isSaving = $state(false)

  function formatRelativeTime(isoString: string): string {
    try {
      const diffMs = Date.now() - new Date(isoString).getTime()
      const diffMins = Math.floor(diffMs / 60000)
      if (diffMins < 1) return 'Agora mesmo'
      if (diffMins < 60) return `Há ${diffMins} min`
      const diffHours = Math.floor(diffMins / 60)
      if (diffHours < 24) return `Há ${diffHours}h`
      const diffDays = Math.floor(diffHours / 24)
      return `Há ${diffDays} ${diffDays === 1 ? 'dia' : 'dias'}`
    } catch {
      return 'Recentemente'
    }
  }

  function handleOpenExplorer(path: string) {
    window.api.openInExplorer(path)
  }

  function handleDeleteRecent(course: CourseListEntry) {
    courseStore.deleteCourse(course.id)
  }

  function startEditing(course: CourseListEntry) {
    editingCourseId = course.id
    editTitle = course.title
  }

  async function saveRename(courseId: string) {
    const trimmed = editTitle.trim()
    if (!trimmed) {
      editingCourseId = null
      return
    }
    isSaving = true
    try {
      await courseStore.renameCourse(courseId, trimmed)
    } finally {
      isSaving = false
      editingCourseId = null
    }
  }

  function cancelRename() {
    editingCourseId = null
  }
</script>

{#if courseStore.recentCourses.length > 0}
  <section class="space-y-3">
    <!-- Section Header -->
    <div class="flex items-center justify-between">
      <div class="flex items-center gap-2.5">
        <div class="p-1.5 rounded-lg bg-amber-500/10 text-amber-400 border border-amber-500/20">
          <History class="w-4 h-4" />
        </div>
        <div class="flex items-center gap-2">
          <h2 class="text-sm font-bold text-zinc-200 uppercase tracking-wider">Acesso Rápido</h2>
          <span class="text-[10px] font-bold px-2 py-0.5 rounded-full bg-amber-500/15 text-amber-400 border border-amber-500/30 font-mono">
            {courseStore.recentCourses.length}
          </span>
        </div>
      </div>

      <span class="text-[11px] text-zinc-500 font-mono">
        Deslize para ver mais
      </span>
    </div>

    <!-- Horizontal Compact Shelf -->
    <div class="flex items-stretch gap-3 overflow-x-auto pb-2 pt-0.5 scrollbar-thin">
      {#each courseStore.recentCourses as course (course.id)}
        <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
        <div
          class="group relative w-72 sm:w-80 shrink-0 rounded-xl border border-zinc-800/80 bg-zinc-900/80 hover:bg-zinc-850 hover:border-amber-500/40 p-3.5 transition-all flex flex-col justify-between shadow-sm hover:shadow-md cursor-pointer select-none hover:-translate-y-0.5"
          onclick={() => {
            if (editingCourseId !== course.id) {
              onOpenCourse?.(course.id, false)
            }
          }}
        >
          <div>
            {#if editingCourseId === course.id}
              <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
              <div class="mb-2" onclick={(e) => e.stopPropagation()}>
                <div class="flex items-center gap-1.5">
                  <input
                    bind:value={editTitle}
                    type="text"
                    class="flex-1 bg-zinc-950 border border-amber-500 rounded-lg px-2 py-0.5 text-xs font-semibold text-white focus:outline-none focus:ring-1 focus:ring-amber-500"
                    disabled={isSaving}
                    onkeydown={(e) => {
                      if (e.key === 'Enter') saveRename(course.id)
                      if (e.key === 'Escape') cancelRename()
                    }}
                  />
                  <button
                    class="p-1 bg-emerald-600 hover:bg-emerald-500 text-white rounded-md transition-colors shrink-0"
                    title="Salvar"
                    disabled={isSaving}
                    onclick={() => saveRename(course.id)}
                  >
                    <Check class="w-3 h-3" />
                  </button>
                  <button
                    class="p-1 bg-zinc-800 hover:bg-zinc-700 text-zinc-300 rounded-md transition-colors shrink-0"
                    title="Cancelar"
                    disabled={isSaving}
                    onclick={cancelRename}
                  >
                    <X class="w-3 h-3" />
                  </button>
                </div>
              </div>
            {:else}
              <div class="flex items-start justify-between gap-2 mb-1.5">
                <h3
                  class="text-xs font-bold text-zinc-100 line-clamp-1 group-hover:text-amber-300 transition-colors"
                  title={course.title}
                >
                  {course.title}
                </h3>
                <div class="flex items-center gap-0.5 opacity-60 group-hover:opacity-100 transition-opacity shrink-0">
                  <button
                    class="p-1 rounded text-zinc-400 hover:text-amber-300 hover:bg-zinc-800 transition-colors"
                    title="Renomear curso"
                    onclick={(e) => {
                      e.stopPropagation()
                      startEditing(course)
                    }}
                  >
                    <Pencil class="w-3 h-3" />
                  </button>
                  <button
                    class="p-1 rounded text-zinc-500 hover:text-red-400 hover:bg-red-500/10 transition-colors"
                    title="Remover do histórico recente"
                    onclick={(e) => {
                      e.stopPropagation()
                      handleDeleteRecent(course)
                    }}
                  >
                    <Trash2 class="w-3 h-3" />
                  </button>
                </div>
              </div>
            {/if}

            <!-- Folder path -->
            <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
            <div
              class="flex items-center gap-1 text-[11px] text-zinc-500 font-mono truncate mb-2.5 hover:text-zinc-300 transition-colors"
              title={`Mostrar no Explorer: ${course.rootPath}`}
              onclick={(e) => {
                e.stopPropagation()
                handleOpenExplorer(course.rootPath)
              }}
            >
              <Folder class="w-3 h-3 text-zinc-600 shrink-0" />
              <span class="truncate">{course.rootPath}</span>
            </div>
          </div>

          <!-- Footer: Relative Time + Action -->
          <div class="pt-2 border-t border-zinc-800/80 flex items-center justify-between gap-2">
            <span class="text-[10px] text-zinc-400 flex items-center gap-1 font-mono">
              <Clock class="w-3 h-3 text-zinc-500" />
              {formatRelativeTime(course.lastAccessedAt)}
            </span>

            <div class="flex items-center gap-1">
              <button
                class="p-1 rounded-md text-zinc-400 hover:text-white hover:bg-zinc-800 transition-colors"
                title="Mostrar pasta no Explorer"
                onclick={(e) => {
                  e.stopPropagation()
                  handleOpenExplorer(course.rootPath)
                }}
              >
                <FolderOpen class="w-3.5 h-3.5" />
              </button>
              <button
                class="inline-flex items-center gap-1 px-2.5 py-1 bg-zinc-800 hover:bg-amber-500 hover:text-zinc-950 text-zinc-200 text-xs font-semibold rounded-md transition-all active:scale-95 shadow-sm"
                onclick={(e) => {
                  e.stopPropagation()
                  onOpenCourse?.(course.id, false)
                }}
              >
                <span>Acessar</span>
                <ChevronRight class="w-3 h-3" />
              </button>
            </div>
          </div>
        </div>
      {/each}
    </div>
  </section>
{/if}
