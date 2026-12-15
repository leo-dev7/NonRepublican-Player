<script lang="ts">
  import { onMount, tick } from 'svelte'
  import { useCourseStore } from '../../stores/courseStore'
  import {
    Search,
    BookOpen,
    Play,
    FileText,
    FileCode,
    Archive,
    Paperclip
  } from 'lucide-svelte'
  import type { AttachmentKind, Module } from '@shared/types/course'

  interface Props {
    onClose?: () => void
    onOpenCourse?: (id: string) => void
    onPlayLesson?: (id: string, courseId: string) => void
    onOpenMaterial?: (path: string, courseId: string) => void
  }

  let { onClose, onOpenCourse, onPlayLesson, onOpenMaterial }: Props = $props()

  const courseStore = useCourseStore()
  let query = $state('')
  let selectedIndex = $state(0)
  let inputRef: HTMLInputElement | null = $state(null)

  interface SearchResult {
    type: 'course' | 'lesson' | 'material'
    id: string
    title: string
    subtitle?: string
    courseId: string
    resourcePath?: string
    kind?: AttachmentKind
    sizeBytes?: number
  }

  function getIconForKind(kind?: AttachmentKind) {
    switch (kind) {
      case 'pdf':
      case 'text':
        return FileText
      case 'code':
        return FileCode
      case 'archive':
        return Archive
      default:
        return Paperclip
    }
  }

  function formatBytes(bytes?: number): string {
    if (!bytes || bytes <= 0) return ''
    if (bytes < 1024) return `${bytes} B`
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`
    return `${(bytes / (1024 * 1024)).toFixed(1)} MB`
  }

  let results = $derived.by((): SearchResult[] => {
    const q = query.toLowerCase().trim()
    const items: SearchResult[] = []

    const allCourses = [...courseStore.courses]
    if (courseStore.activeCourse) {
      const idx = allCourses.findIndex((c) => c.id === courseStore.activeCourse?.id)
      if (idx > 0) {
        const [cur] = allCourses.splice(idx, 1)
        allCourses.unshift(cur)
      }
    }

    for (const course of allCourses) {
      if (items.length >= 40) break

      if (!q || course.cleanTitle.toLowerCase().includes(q)) {
        items.push({
          type: 'course',
          id: course.id,
          courseId: course.id,
          title: course.cleanTitle,
          subtitle: `${course.totalLessonsCount} aulas`
        })
        if (items.length >= 40) return items
      }

      if (q) {
        if (course.attachments && course.attachments.length > 0) {
          for (const att of course.attachments) {
            if (items.length >= 40) break
            const matchesTitle = att.cleanTitle.toLowerCase().includes(q)
            const matchesFilename = att.filename.toLowerCase().includes(q)
            const matchesExt = att.extension.toLowerCase().replace('.', '') === q || att.kind.toLowerCase() === q
            if (matchesTitle || matchesFilename || matchesExt) {
              items.push({
                type: 'material',
                id: att.id,
                title: att.cleanTitle || att.filename,
                subtitle: `${course.cleanTitle} → Materiais Gerais`,
                courseId: course.id,
                resourcePath: att.absolutePath,
                kind: att.kind,
                sizeBytes: att.sizeBytes
              })
            }
          }
        }

        function searchModuleTree(mods: Module[], breadcrumb: string) {
          for (const mod of mods) {
            if (items.length >= 40) return
            const currentBreadcrumb = breadcrumb ? `${breadcrumb} → ${mod.cleanTitle}` : mod.cleanTitle

            if (mod.attachments && mod.attachments.length > 0) {
              for (const att of mod.attachments) {
                if (items.length >= 40) return
                const matchesTitle = att.cleanTitle.toLowerCase().includes(q)
                const matchesFilename = att.filename.toLowerCase().includes(q)
                const matchesExt = att.extension.toLowerCase().replace('.', '') === q || att.kind.toLowerCase() === q
                if (matchesTitle || matchesFilename || matchesExt) {
                  items.push({
                    type: 'material',
                    id: att.id,
                    title: att.cleanTitle || att.filename,
                    subtitle: `${course.cleanTitle} → ${currentBreadcrumb}`,
                    courseId: course.id,
                    resourcePath: att.absolutePath,
                    kind: att.kind,
                    sizeBytes: att.sizeBytes
                  })
                }
              }
            }

            if (mod.lessons && mod.lessons.length > 0) {
              for (const lesson of mod.lessons) {
                if (items.length >= 40) return
                if (lesson.cleanTitle.toLowerCase().includes(q) || lesson.originalFilename.toLowerCase().includes(q)) {
                  items.push({
                    type: 'lesson',
                    id: lesson.id,
                    title: lesson.cleanTitle,
                    subtitle: `${course.cleanTitle} → ${currentBreadcrumb}`,
                    courseId: course.id
                  })
                }

                if (lesson.attachments && lesson.attachments.length > 0) {
                  for (const att of lesson.attachments) {
                    if (items.length >= 40) return
                    const matchesTitle = att.cleanTitle.toLowerCase().includes(q)
                    const matchesFilename = att.filename.toLowerCase().includes(q)
                    const matchesExt = att.extension.toLowerCase().replace('.', '') === q || att.kind.toLowerCase() === q
                    if (matchesTitle || matchesFilename || matchesExt) {
                      items.push({
                        type: 'material',
                        id: att.id,
                        title: att.cleanTitle || att.filename,
                        subtitle: `${course.cleanTitle} → ${currentBreadcrumb} → ${lesson.cleanTitle}`,
                        courseId: course.id,
                        resourcePath: att.absolutePath,
                        kind: att.kind,
                        sizeBytes: att.sizeBytes
                      })
                    }
                  }
                }
              }
            }

            if (mod.subModules && mod.subModules.length > 0) {
              searchModuleTree(mod.subModules, currentBreadcrumb)
            }
          }
        }

        searchModuleTree(course.modules, '')
        if (items.length >= 40) return items
      }
    }

    return items
  })

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === 'ArrowDown') {
      e.preventDefault()
      selectedIndex = Math.min(selectedIndex + 1, Math.max(0, results.length - 1))
    } else if (e.key === 'ArrowUp') {
      e.preventDefault()
      selectedIndex = Math.max(selectedIndex - 1, 0)
    } else if (e.key === 'Enter') {
      e.preventDefault()
      selectItem(selectedIndex)
    }
  }

  function selectItem(index: number) {
    const item = results[index]
    if (!item) return
    onClose?.()

    if (item.type === 'course') {
      onOpenCourse?.(item.courseId)
    } else if (item.type === 'lesson') {
      onPlayLesson?.(item.id, item.courseId)
    } else if (item.type === 'material') {
      if (item.resourcePath) {
        onOpenMaterial?.(item.resourcePath, item.courseId)
      }
    }
  }

  onMount(() => {
    tick().then(() => inputRef?.focus())
  })
</script>

<div
  role="dialog"
  aria-modal="true"
  tabindex="-1"
  class="fixed inset-0 z-50 flex items-start justify-center pt-[15vh]"
  onclick={(e) => {
    if (e.target === e.currentTarget) onClose?.()
  }}
  onkeydown={handleKeydown}
>
  <!-- Backdrop -->
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div class="absolute inset-0 bg-black/60 backdrop-blur-sm" onclick={() => onClose?.()}></div>

  <div
    class="relative w-full max-w-2xl bg-zinc-900 rounded-xl border border-zinc-700 shadow-2xl overflow-hidden animate-fade-in"
  >
    <!-- Search Input -->
    <div class="flex items-center gap-3 px-4 py-3 border-b border-zinc-800">
      <Search class="w-5 h-5 text-indigo-400 shrink-0" />
      <input
        bind:this={inputRef}
        bind:value={query}
        type="text"
        placeholder="Buscar aulas, vídeos, materiais (PDF, código, slides, zip)..."
        class="flex-1 bg-transparent text-sm text-zinc-100 placeholder-zinc-500 focus:outline-none"
      />
      <kbd class="text-[10px] text-zinc-500 bg-zinc-800 px-1.5 py-0.5 rounded font-mono">ESC</kbd>
    </div>

    <!-- Results Count Bar -->
    {#if query && results.length > 0}
      <div class="px-4 py-1.5 bg-zinc-950/40 border-b border-zinc-800/60 text-[11px] text-zinc-400 flex items-center justify-between">
        <span>{results.length} resultado(s) encontrado(s)</span>
        <span class="text-zinc-500">Pressione Enter para abrir</span>
      </div>
    {/if}

    <!-- Results List -->
    <div class="max-h-96 overflow-y-auto py-2">
      {#if results.length === 0}
        <div class="px-4 py-10 text-center text-sm text-zinc-500">
          {query ? 'Nenhum resultado encontrado para esta busca' : 'Digite para buscar cursos, aulas e materiais de estudo...'}
        </div>
      {:else}
        {#each results as item, i (`${item.type}-${item.id}`)}
          {@const isSelected = i === selectedIndex}
          {@const Icon = item.type === 'course' ? BookOpen : item.type === 'lesson' ? Play : getIconForKind(item.kind)}
          <button
            class="w-full flex items-center gap-3 px-4 py-2.5 text-left transition-colors group {isSelected ? 'bg-zinc-800 text-white' : 'hover:bg-zinc-800/50 text-zinc-300'}"
            onclick={() => selectItem(i)}
            onmouseenter={() => (selectedIndex = i)}
          >
            <!-- Icon -->
            <div
              class="w-7 h-7 rounded-lg flex items-center justify-center shrink-0 {
                item.type === 'course' ? 'bg-indigo-500/10 text-indigo-400' :
                item.type === 'lesson' ? 'bg-emerald-500/10 text-emerald-400' :
                item.kind === 'pdf' ? 'bg-rose-500/10 text-rose-400' :
                item.kind === 'code' ? 'bg-sky-500/10 text-sky-400' :
                item.kind === 'archive' ? 'bg-amber-500/10 text-amber-400' :
                'bg-purple-500/10 text-purple-400'
              }"
            >
              <Icon class="w-4 h-4" />
            </div>

            <div class="flex-1 min-w-0">
              <div class="text-sm font-medium text-zinc-200 group-hover:text-white truncate flex items-center gap-2">
                <span>{item.title}</span>
                {#if item.sizeBytes}
                  <span class="text-[10px] text-zinc-500 font-mono">
                    ({formatBytes(item.sizeBytes)})
                  </span>
                {/if}
              </div>
              {#if item.subtitle}
                <div class="text-xs text-zinc-500 truncate mt-0.5">
                  {item.subtitle}
                </div>
              {/if}
            </div>

            <!-- Type Badge -->
            <span
              class="text-[9px] uppercase tracking-wider font-mono px-2 py-0.5 rounded shrink-0 font-semibold {
                item.type === 'course' ? 'bg-indigo-950/80 text-indigo-300 border border-indigo-800/50' :
                item.type === 'lesson' ? 'bg-emerald-950/80 text-emerald-300 border border-emerald-800/50' :
                item.kind === 'pdf' ? 'bg-rose-950/80 text-rose-300 border border-rose-800/50' :
                item.kind === 'code' ? 'bg-sky-950/80 text-sky-300 border border-sky-800/50' :
                item.kind === 'archive' ? 'bg-amber-950/80 text-amber-300 border border-amber-800/50' :
                'bg-purple-950/80 text-purple-300 border border-purple-800/50'
              }"
            >
              {item.type === 'course' ? 'Curso' : item.type === 'lesson' ? 'Aula' : item.kind?.toUpperCase() || 'Material'}
            </span>
          </button>
        {/each}
      {/if}
    </div>
  </div>
</div>
