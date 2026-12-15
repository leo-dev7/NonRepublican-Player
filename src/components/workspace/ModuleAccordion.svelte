<script lang="ts">
  import {
    ChevronDown,
    ChevronRight,
    Folder,
    FolderOpen,
    FileText,
    FileCode,
    Archive,
    File,
    ExternalLink
  } from 'lucide-svelte'
  import type { Module, Attachment, Lesson } from '@shared/types/course'
  import { useTimeFormat } from '../../composables/useTimeFormat'
  import { useCourseStore } from '../../stores/courseStore'
  import LessonRow from './LessonRow.svelte'
  import ModuleAccordion from './ModuleAccordion.svelte'

  const sharedCollator = new Intl.Collator(undefined, { numeric: true, sensitivity: 'base' })

  interface Props {
    module: Module
    activeLessonId: string | null
    mpcActiveLessonId?: string
    mpcActiveFilePath?: string
    depth?: number
    filterText?: string
    sortMode?: 'original' | 'alphabetical'
    onSelectLesson?: (id: string) => void
    onPlayLesson?: (id: string) => void
    onToggleComplete?: (id: string, value: boolean) => void
    onOpenResource?: (path: string) => void
  }

  let {
    module,
    activeLessonId,
    mpcActiveLessonId = '',
    mpcActiveFilePath = '',
    depth = 0,
    filterText = '',
    sortMode = 'original',
    onSelectLesson,
    onPlayLesson,
    onToggleComplete,
    onOpenResource
  }: Props = $props()

  const courseStore = useCourseStore()
  const { msToTime } = useTimeFormat()

  let sortedSubModules = $derived.by(() => {
    if (!module.subModules || module.subModules.length === 0) return []
    if (sortMode === 'alphabetical') {
      return [...module.subModules].sort((a, b) =>
        sharedCollator.compare(a.cleanTitle || a.title || '', b.cleanTitle || b.title || '')
      )
    }
    return module.subModules
  })

  function moduleContainsTarget(mod: Module, target: string | null | undefined): boolean {
    if (!target) return false
    const tNorm = target.toLowerCase().replace(/\\/g, '/').trim()

    if (mod.id === target) return true

    if (mod.attachments) {
      for (const att of mod.attachments) {
        if (att.id === target) return true
        if (att.absolutePath && att.absolutePath.toLowerCase().replace(/\\/g, '/') === tNorm) return true
        if (att.relativePath && att.relativePath.toLowerCase().replace(/\\/g, '/') === tNorm) return true
        if (att.filename && att.filename.toLowerCase() === tNorm) return true
      }
    }

    if (mod.lessons) {
      for (const l of mod.lessons) {
        if (l.id === target) return true
        if (l.absolutePath && l.absolutePath.toLowerCase().replace(/\\/g, '/') === tNorm) return true
        if (l.relativePath && l.relativePath.toLowerCase().replace(/\\/g, '/') === tNorm) return true
        if (l.originalFilename && l.originalFilename.toLowerCase() === tNorm) return true

        if (l.attachments) {
          for (const att of l.attachments) {
            if (att.id === target) return true
            if (att.absolutePath && att.absolutePath.toLowerCase().replace(/\\/g, '/') === tNorm) return true
            if (att.relativePath && att.relativePath.toLowerCase().replace(/\\/g, '/') === tNorm) return true
          }
        }
      }
    }

    if (mod.subModules && mod.subModules.length > 0) {
      for (const sub of mod.subModules) {
        if (moduleContainsTarget(sub, target)) return true
      }
    }

    return false
  }

  function moduleContainsFilter(mod: Module, q: string): boolean {
    if (!q) return true
    const query = q.toLowerCase()
    if (mod.cleanTitle && mod.cleanTitle.toLowerCase().includes(query)) return true
    if (mod.title && mod.title.toLowerCase().includes(query)) return true
    if (
      mod.lessons &&
      mod.lessons.some(
        (l) =>
          (l.cleanTitle && l.cleanTitle.toLowerCase().includes(query)) ||
          (l.originalFilename && l.originalFilename.toLowerCase().includes(query))
      )
    )
      return true
    if (
      mod.attachments &&
      mod.attachments.some(
        (a) =>
          (a.cleanTitle && a.cleanTitle.toLowerCase().includes(query)) ||
          (a.filename && a.filename.toLowerCase().includes(query)) ||
          (a.extension && a.extension.toLowerCase().includes(query))
      )
    )
      return true
    if (mod.subModules && mod.subModules.length > 0) {
      return mod.subModules.some((sm) => moduleContainsFilter(sm, query))
    }
    return false
  }

  let expanded = $state(false)

  $effect(() => {
    const target = courseStore.targetExpandKey
    if (target && moduleContainsTarget(module, target)) {
      expanded = true
    }
  })

  $effect(() => {
    if (filterText && filterText.trim().length > 0 && moduleContainsFilter(module, filterText.trim())) {
      expanded = true
    }
  })

  let hasMatches = $derived.by(() => {
    if (!filterText || !filterText.trim()) return true
    return moduleContainsFilter(module, filterText.trim().toLowerCase())
  })

  function isTargetAttachment(att: Attachment): boolean {
    if (!courseStore.targetExpandKey) return false
    const tNorm = courseStore.targetExpandKey.toLowerCase().replace(/\\/g, '/').trim()
    return (
      att.id === courseStore.targetExpandKey ||
      (!!att.absolutePath && att.absolutePath.toLowerCase().replace(/\\/g, '/') === tNorm) ||
      (!!att.relativePath && att.relativePath.toLowerCase().replace(/\\/g, '/') === tNorm)
    )
  }

  interface SectionItem {
    id: string
    type: 'lesson' | 'attachment'
    sortKey: string
    lesson?: Lesson
    attachment?: Attachment
  }

  let sectionItems = $derived.by((): SectionItem[] => {
    const items: SectionItem[] = []
    const filter = (filterText || '').toLowerCase().trim()

    if (module.lessons) {
      for (const l of module.lessons) {
        if (
          !filter ||
          (l.cleanTitle && l.cleanTitle.toLowerCase().includes(filter)) ||
          (l.originalFilename && l.originalFilename.toLowerCase().includes(filter))
        ) {
          items.push({
            id: l.id,
            type: 'lesson',
            sortKey: l.originalFilename || l.cleanTitle || l.id || '',
            lesson: l
          })
        }
      }
    }
    if (module.attachments) {
      for (const a of module.attachments) {
        if (
          !filter ||
          (a.cleanTitle && a.cleanTitle.toLowerCase().includes(filter)) ||
          (a.filename && a.filename.toLowerCase().includes(filter)) ||
          (a.extension && a.extension.toLowerCase().includes(filter))
        ) {
          items.push({
            id: a.id,
            type: 'attachment',
            sortKey: a.filename || a.cleanTitle || a.id || '',
            attachment: a
          })
        }
      }
    }
    items.sort((a, b) => sharedCollator.compare(a.sortKey || '', b.sortKey || ''))
    return items
  })

  let totalVideosCount = $derived.by(() => {
    function countLessons(m: Module): number {
      let count = m.lessons ? m.lessons.length : 0
      if (m.subModules && m.subModules.length > 0) {
        for (const sub of m.subModules) {
          count += countLessons(sub)
        }
      }
      return count
    }
    return countLessons(module)
  })

  let isAllCompleted = $derived.by(() => {
    if (totalVideosCount === 0) return false
    function checkAll(m: Module): boolean {
      if (m.lessons && m.lessons.some((l) => !l.isCompleted)) {
        return false
      }
      if (m.subModules && m.subModules.length > 0) {
        for (const sub of m.subModules) {
          if (!checkAll(sub)) return false
        }
      }
      return true
    }
    return checkAll(module)
  })

  let hasPartialCompletion = $derived.by(() => {
    if (isAllCompleted) return false
    function countDone(m: Module): number {
      let done = m.lessons ? m.lessons.filter((l) => l.isCompleted).length : 0
      if (m.subModules && m.subModules.length > 0) {
        for (const sm of m.subModules) {
          done += countDone(sm)
        }
      }
      return done
    }
    return countDone(module) > 0
  })

  async function handleToggleModuleComplete(e: MouseEvent) {
    e.stopPropagation()
    const targetState = !isAllCompleted
    await courseStore.markModuleComplete(module, targetState)
  }

  let progress = $derived.by(() => {
    const total = totalVideosCount
    if (total === 0) return 0
    return Math.round(((module.completedLessonsCount || 0) / total) * 100)
  })

  function formatFileSize(bytes: number): string {
    if (!bytes || bytes <= 0) return ''
    if (bytes < 1024) return `${bytes} B`
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`
    return `${(bytes / (1024 * 1024)).toFixed(1)} MB`
  }

  function getIconForKind(kind: string) {
    switch (kind) {
      case 'pdf':
        return FileText
      case 'code':
        return FileCode
      case 'archive':
        return Archive
      case 'text':
        return FileText
      default:
        return File
    }
  }

  async function handleOpenMaterial(att: Attachment) {
    onOpenResource?.(att.absolutePath)
    await window.api.openPath(att.absolutePath)
  }

  function handleShowInExplorer(att: Attachment) {
    window.api.openInExplorer(att.absolutePath)
  }
</script>

{#if depth === 0 && hasMatches}
  <div
    class="mb-2.5 rounded-xl border overflow-hidden shadow-sm transition-all ring-1 ring-inset ring-white/[0.03] {
      isAllCompleted
        ? 'border-emerald-500/35 bg-zinc-900/75'
        : 'border-zinc-800/90 bg-zinc-900/75 hover:border-zinc-700/90'
    }"
  >
    <!-- Header Pasta Pai -->
    <!-- svelte-ignore a11y_click_events_have_key_events -->
    <div
      role="button"
      tabindex="0"
      class="w-full flex items-center gap-2.5 px-3 py-2.5 text-left border-b transition-colors group select-none cursor-pointer {
        isAllCompleted
          ? 'bg-emerald-950/20 hover:bg-emerald-900/30 border-emerald-500/20'
          : 'bg-zinc-850/70 hover:bg-zinc-800 border-zinc-800/40'
      }"
      onclick={() => (expanded = !expanded)}
      onkeydown={(e) => {
        if (e.key === 'Enter' || e.key === ' ') {
          e.preventDefault()
          expanded = !expanded
        }
      }}
    >
      {#if expanded}
        <ChevronDown class="w-4 h-4 text-zinc-400 group-hover:text-zinc-200 shrink-0 transition-transform" />
      {:else}
        <ChevronRight class="w-4 h-4 text-zinc-400 group-hover:text-zinc-200 shrink-0 transition-transform" />
      {/if}

      <!-- Marcador de Conclusão do Módulo (Antes do título, semelhante às aulas) -->
      {#if totalVideosCount > 0}
        <!-- svelte-ignore a11y_click_events_have_key_events -->
        <div
          role="button"
          tabindex="0"
          class="shrink-0 w-4 h-4 rounded border flex items-center justify-center transition-all cursor-pointer {
            isAllCompleted
              ? 'bg-emerald-500 border-emerald-500 text-white shadow-sm'
              : (hasPartialCompletion
                  ? 'border-emerald-500/80 bg-emerald-950/40 hover:border-emerald-400'
                  : 'border-zinc-600 hover:border-zinc-400 bg-zinc-900/60')
          }"
          title={isAllCompleted ? 'Desmarcar todas as aulas deste módulo' : 'Marcar todas as aulas deste módulo como concluídas'}
          onclick={(e) => {
            e.stopPropagation()
            handleToggleModuleComplete(e)
          }}
          onkeydown={(e) => {
            if (e.key === 'Enter' || e.key === ' ') {
              e.preventDefault()
              e.stopPropagation()
              handleToggleModuleComplete(e as any)
            }
          }}
        >
          {#if isAllCompleted}
            <svg class="w-2.5 h-2.5 text-white" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="3">
              <path stroke-linecap="round" stroke-linejoin="round" d="M5 13l4 4L19 7" />
            </svg>
          {:else if hasPartialCompletion}
            <div class="w-2 h-0.5 bg-emerald-400 rounded-full"></div>
          {/if}
        </div>
      {/if}

      <!-- Section Indicator Tag -->
      <div
        class="w-5 h-5 rounded-md flex items-center justify-center font-bold text-[10px] shrink-0 transition-colors {
          isAllCompleted
            ? 'bg-emerald-500/20 border border-emerald-500/40 text-emerald-400'
            : 'bg-indigo-500/10 border border-indigo-500/30 text-indigo-400'
        }"
      >
        {isAllCompleted ? '✓' : (module.order >= 0 ? module.order + 1 : '★')}
      </div>

      <div class="flex-1 min-w-0">
        <div
          class="text-xs font-bold truncate transition-colors {
            isAllCompleted ? 'text-emerald-300 group-hover:text-emerald-200' : 'text-zinc-100 group-hover:text-white'
          }"
          title={module.cleanTitle}
        >
          {module.cleanTitle}
        </div>
        <div class="text-[10px] text-zinc-400 mt-0.5 flex items-center gap-1.5 flex-wrap">
          {#if totalVideosCount > 0}
            <span class={isAllCompleted ? 'text-emerald-400 font-medium' : ''}>
              {module.completedLessonsCount}/{totalVideosCount} aulas
            </span>
            {#if module.totalDurationMs}
              <span>• {msToTime(module.totalDurationMs)}</span>
            {/if}
          {/if}
          {#if module.attachments && module.attachments.length > 0}
            <span class="text-zinc-400">• {module.attachments.length} {module.attachments.length === 1 ? 'material' : 'materiais'}</span>
          {/if}
          {#if module.subModules && module.subModules.length > 0}
            <span class="text-indigo-400/90">• {module.subModules.length} {module.subModules.length === 1 ? 'subpasta' : 'subpastas'}</span>
          {/if}
        </div>
      </div>

      <!-- Mini Progress bar -->
      {#if totalVideosCount > 0}
        <div class="w-8 h-1.5 bg-zinc-800 rounded-full overflow-hidden shrink-0">
          <div
            class="h-full rounded-full transition-all duration-300 {progress === 100 ? 'bg-emerald-500' : 'bg-indigo-500'}"
            style="width: {progress}%"
          ></div>
        </div>
      {/if}
    </div>

    <!-- Expanded Body Pasta Pai -->
    {#if expanded}
      <div class="p-1.5 space-y-1 bg-zinc-900/30">
        {#each sectionItems as item (item.id)}
          {#if item.type === 'lesson' && item.lesson}
            <LessonRow
              lesson={item.lesson}
              isActive={item.lesson.id === activeLessonId}
              isPlaying={
                item.lesson.id === mpcActiveLessonId ||
                (!!mpcActiveFilePath && mpcActiveFilePath.toLowerCase().replace(/\\/g, '/').endsWith(item.lesson.relativePath.toLowerCase().replace(/\\/g, '/')))
              }
              onSelect={() => onSelectLesson?.(item.lesson!.id)}
              onPlay={() => onPlayLesson?.(item.lesson!.id)}
              onToggleComplete={(val) => onToggleComplete?.(item.lesson!.id, val)}
              onOpenResource={(path) => onOpenResource?.(path)}
            />
          {:else if item.type === 'attachment' && item.attachment}
            {@const att = item.attachment}
            {@const Icon = getIconForKind(att.kind)}
            {@const isTarget = isTargetAttachment(att)}
            <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
            <div
              class="flex items-center justify-between gap-2 px-2.5 py-1.5 rounded-lg text-xs hover:bg-zinc-800/60 cursor-pointer group text-zinc-300 transition-colors {
                isTarget ? 'bg-indigo-950/70 border border-indigo-500/80 text-white shadow-sm ring-1 ring-indigo-400/50' : ''
              }"
              title="Abrir material: {att.filename}"
              onclick={() => handleOpenMaterial(att)}
            >
              <div class="flex items-center gap-2 min-w-0 flex-1">
                <Icon
                  class="w-3.5 h-3.5 shrink-0 {
                    att.kind === 'pdf' ? 'text-rose-400' :
                    att.kind === 'code' ? 'text-sky-400' :
                    att.kind === 'archive' ? 'text-amber-400' :
                    att.kind === 'text' ? 'text-emerald-400' :
                    'text-zinc-400'
                  }"
                />
                <span class="truncate text-zinc-300 group-hover:text-white transition-colors {isTarget ? 'text-indigo-200 font-medium' : ''}">
                  {att.cleanTitle}
                </span>
                {#if att.sizeBytes}
                  <span class="text-[10px] text-zinc-500 font-mono shrink-0">
                    ({formatFileSize(att.sizeBytes)})
                  </span>
                {/if}
              </div>

              <div class="flex items-center gap-1 opacity-0 group-hover:opacity-100 transition-opacity shrink-0">
                <button
                  class="p-1 rounded text-zinc-400 hover:text-white hover:bg-zinc-700/60 transition-colors"
                  title="Mostrar arquivo no Windows Explorer"
                  onclick={(e) => {
                    e.stopPropagation()
                    handleShowInExplorer(att)
                  }}
                >
                  <FolderOpen class="w-3 h-3" />
                </button>
                <button
                  class="p-1 rounded text-zinc-400 hover:text-indigo-300 hover:bg-zinc-700/60 transition-colors"
                  title="Abrir no aplicativo padrão"
                  onclick={(e) => {
                    e.stopPropagation()
                    handleOpenMaterial(att)
                  }}
                >
                  <ExternalLink class="w-3 h-3" />
                </button>
              </div>
            </div>
          {/if}
        {/each}

        <!-- Subfolders List (Recursive Child Modules) -->
        {#if sortedSubModules.length > 0}
          <div class="pt-1 space-y-1">
            {#each sortedSubModules as sub (sub.id)}
              <ModuleAccordion
                module={sub}
                {activeLessonId}
                {mpcActiveLessonId}
                {mpcActiveFilePath}
                depth={1}
                {filterText}
                {sortMode}
                {onSelectLesson}
                {onPlayLesson}
                {onToggleComplete}
                {onOpenResource}
              />
            {/each}
          </div>
        {/if}
      </div>
    {/if}
  </div>
{:else if hasMatches}
  <!-- NESTED SUBFOLDER (SUBPASTA - DEPTH > 0) -->
  <div
    class="my-1 rounded-lg border overflow-hidden shadow-sm transition-all ring-1 ring-inset ring-white/[0.02] {
      isAllCompleted
        ? 'border-emerald-500/35 bg-emerald-950/20 border-l-2 border-l-emerald-500'
        : 'border-zinc-800/80 bg-zinc-950/60 border-l-2 border-l-amber-500/70 hover:border-zinc-700/80'
    }"
    style="margin-left: {(depth - 1) * 12 + 6}px;"
  >
    <!-- Header Subpasta (Closed by default) -->
    <!-- svelte-ignore a11y_click_events_have_key_events -->
    <div
      role="button"
      tabindex="0"
      class="w-full flex items-center gap-2 px-2.5 py-1.5 text-left transition-colors group select-none cursor-pointer {
        isAllCompleted
          ? 'bg-emerald-950/30 hover:bg-emerald-900/40'
          : 'bg-zinc-900/60 hover:bg-zinc-850/80'
      }"
      onclick={() => (expanded = !expanded)}
      onkeydown={(e) => {
        if (e.key === 'Enter' || e.key === ' ') {
          e.preventDefault()
          expanded = !expanded
        }
      }}
    >
      {#if expanded}
        <ChevronDown
          class="w-3.5 h-3.5 shrink-0 transition-colors {isAllCompleted ? 'text-emerald-400 group-hover:text-emerald-200' : 'text-zinc-400 group-hover:text-zinc-200'}"
        />
      {:else}
        <ChevronRight
          class="w-3.5 h-3.5 shrink-0 transition-colors {isAllCompleted ? 'text-emerald-400 group-hover:text-emerald-200' : 'text-zinc-400 group-hover:text-zinc-200'}"
        />
      {/if}

      <!-- Marcador de Conclusão do Submódulo (Exatamente antes do título, igual ao das aulas) -->
      {#if totalVideosCount > 0}
        <!-- svelte-ignore a11y_click_events_have_key_events -->
        <div
          role="button"
          tabindex="0"
          class="shrink-0 w-3.5 h-3.5 rounded border flex items-center justify-center transition-all cursor-pointer {
            isAllCompleted
              ? 'bg-emerald-500 border-emerald-500 text-white shadow-sm'
              : (hasPartialCompletion
                  ? 'border-emerald-500/80 bg-emerald-950/40 hover:border-emerald-400'
                  : 'border-zinc-600 hover:border-zinc-400 bg-zinc-900/60')
          }"
          title={isAllCompleted ? 'Desmarcar todas as aulas deste submódulo' : 'Marcar todas as aulas deste submódulo como concluídas'}
          onclick={(e) => {
            e.stopPropagation()
            handleToggleModuleComplete(e)
          }}
          onkeydown={(e) => {
            if (e.key === 'Enter' || e.key === ' ') {
              e.preventDefault()
              e.stopPropagation()
              handleToggleModuleComplete(e as any)
            }
          }}
        >
          {#if isAllCompleted}
            <svg class="w-2.5 h-2.5 text-white" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="3">
              <path stroke-linecap="round" stroke-linejoin="round" d="M5 13l4 4L19 7" />
            </svg>
          {:else if hasPartialCompletion}
            <div class="w-1.5 h-0.5 bg-emerald-400 rounded-full"></div>
          {/if}
        </div>
      {/if}

      {#if expanded}
        <FolderOpen
          class="w-3.5 h-3.5 shrink-0 transition-colors {isAllCompleted ? 'text-emerald-400' : 'text-amber-400'}"
        />
      {:else}
        <Folder
          class="w-3.5 h-3.5 shrink-0 transition-colors {isAllCompleted ? 'text-emerald-400' : 'text-amber-400'}"
        />
      {/if}

      <div class="flex-1 min-w-0">
        <div
          class="text-[11px] font-semibold truncate transition-colors {
            isAllCompleted ? 'text-emerald-300 group-hover:text-emerald-200' : 'text-zinc-200 group-hover:text-amber-300'
          }"
          title={module.cleanTitle}
        >
          {module.cleanTitle}
        </div>
      </div>

      {#if isAllCompleted}
        <span
          class="text-[9px] bg-emerald-500/15 border border-emerald-500/40 px-1.5 py-0.5 rounded text-emerald-400 font-mono shrink-0 flex items-center gap-1"
          title="Todos os vídeos desta subpasta foram concluídos"
        >
          <span class="text-[10px] leading-none">✓</span>
          {sectionItems.length + (module.subModules?.length || 0)} itens
        </span>
      {:else}
        <span
          class="text-[9px] bg-zinc-800/80 border border-zinc-700/60 px-1.5 py-0.5 rounded text-zinc-400 font-mono shrink-0"
        >
          {sectionItems.length + (module.subModules?.length || 0)} itens
        </span>
      {/if}
    </div>

    <!-- Expanded Body Subpasta -->
    {#if expanded}
      <div
        class="p-1 space-y-0.5 bg-black/20 border-t {isAllCompleted ? 'border-emerald-500/20' : 'border-zinc-800/40'}"
      >
        {#each sectionItems as item (item.id)}
          {#if item.type === 'lesson' && item.lesson}
            <LessonRow
              lesson={item.lesson}
              isActive={item.lesson.id === activeLessonId}
              isPlaying={
                item.lesson.id === mpcActiveLessonId ||
                (!!mpcActiveFilePath && mpcActiveFilePath.toLowerCase().replace(/\\/g, '/').endsWith(item.lesson.relativePath.toLowerCase().replace(/\\/g, '/')))
              }
              onSelect={() => onSelectLesson?.(item.lesson!.id)}
              onPlay={() => onPlayLesson?.(item.lesson!.id)}
              onToggleComplete={(val) => onToggleComplete?.(item.lesson!.id, val)}
              onOpenResource={(path) => onOpenResource?.(path)}
            />
          {:else if item.type === 'attachment' && item.attachment}
            {@const att = item.attachment}
            {@const Icon = getIconForKind(att.kind)}
            {@const isTarget = isTargetAttachment(att)}
            <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
            <div
              class="flex items-center justify-between gap-2 px-2.5 py-1.5 rounded-lg text-xs hover:bg-zinc-800/60 cursor-pointer group text-zinc-300 transition-colors {
                isTarget ? 'bg-indigo-950/70 border border-indigo-500/80 text-white shadow-sm ring-1 ring-indigo-400/50' : ''
              }"
              title="Abrir material: {att.filename}"
              onclick={() => handleOpenMaterial(att)}
            >
              <div class="flex items-center gap-2 min-w-0 flex-1">
                <Icon
                  class="w-3.5 h-3.5 shrink-0 {
                    att.kind === 'pdf' ? 'text-rose-400' :
                    att.kind === 'code' ? 'text-sky-400' :
                    att.kind === 'archive' ? 'text-amber-400' :
                    att.kind === 'text' ? 'text-emerald-400' :
                    'text-zinc-400'
                  }"
                />
                <span class="truncate text-zinc-300 group-hover:text-white transition-colors {isTarget ? 'text-indigo-200 font-medium' : ''}">
                  {att.cleanTitle}
                </span>
                {#if att.sizeBytes}
                  <span class="text-[10px] text-zinc-500 font-mono shrink-0">
                    ({formatFileSize(att.sizeBytes)})
                  </span>
                {/if}
              </div>

              <div class="flex items-center gap-1 opacity-0 group-hover:opacity-100 transition-opacity shrink-0">
                <button
                  class="p-1 rounded text-zinc-400 hover:text-white hover:bg-zinc-700/60 transition-colors"
                  title="Mostrar arquivo no Windows Explorer"
                  onclick={(e) => {
                    e.stopPropagation()
                    handleShowInExplorer(att)
                  }}
                >
                  <FolderOpen class="w-3 h-3" />
                </button>
                <button
                  class="p-1 rounded text-zinc-400 hover:text-indigo-300 hover:bg-zinc-700/60 transition-colors"
                  title="Abrir no aplicativo padrão"
                  onclick={(e) => {
                    e.stopPropagation()
                    handleOpenMaterial(att)
                  }}
                >
                  <ExternalLink class="w-3 h-3" />
                </button>
              </div>
            </div>
          {/if}
        {/each}

        <!-- Deeper Nested Subfolders -->
        {#if sortedSubModules.length > 0}
          <div class="pt-0.5 space-y-0.5">
            {#each sortedSubModules as sub (sub.id)}
              <ModuleAccordion
                module={sub}
                {activeLessonId}
                {mpcActiveLessonId}
                {mpcActiveFilePath}
                depth={depth + 1}
                {filterText}
                {sortMode}
                {onSelectLesson}
                {onPlayLesson}
                {onToggleComplete}
                {onOpenResource}
              />
            {/each}
          </div>
        {/if}
      </div>
    {/if}
  </div>
{/if}
