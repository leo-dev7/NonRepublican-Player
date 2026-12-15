<script lang="ts">
  import { onDestroy } from 'svelte'
  import {
    ChevronLeft,
    ChevronRight,
    Layers,
    FolderSync,
    Search,
    Paperclip,
    FileText,
    FileCode,
    Archive,
    File,
    FolderOpen,
    ExternalLink,
    Pencil,
    Check,
    X,
    ArrowDownAZ,
    FolderTree,
    ZoomIn,
    ZoomOut
  } from 'lucide-svelte'
  import type { Course, Attachment } from '@shared/types/course'
  import { useCourseStore } from '../../stores/courseStore'
  import ModuleAccordion from './ModuleAccordion.svelte'

  interface Props {
    course: Course
    activeLessonId: string | null
    mpcActiveLessonId?: string
    mpcActiveFilePath?: string
    onSelectLesson?: (id: string) => void
    onPlayLesson?: (id: string) => void
    onToggleComplete?: (id: string, value: boolean) => void
    onOpenResource?: (path: string) => void
  }

  let {
    course,
    activeLessonId,
    mpcActiveLessonId = '',
    mpcActiveFilePath = '',
    onSelectLesson,
    onPlayLesson,
    onToggleComplete,
    onOpenResource
  }: Props = $props()

  const courseStore = useCourseStore()
  let collapsed = $state(false)
  let sidebarFilter = $state('')

  const sharedCollator = new Intl.Collator(undefined, { numeric: true, sensitivity: 'base' })
  let sortMode = $state<'original' | 'alphabetical'>(
    (localStorage.getItem('nada_subfolder_sort_mode') as 'original' | 'alphabetical') || 'original'
  )

  function toggleSortMode() {
    sortMode = sortMode === 'original' ? 'alphabetical' : 'original'
    try {
      localStorage.setItem('nada_subfolder_sort_mode', sortMode)
    } catch {}
  }

  let sortedModules = $derived.by(() => {
    if (!course?.modules) return []
    if (sortMode === 'alphabetical') {
      return [...course.modules].sort((a, b) => sharedCollator.compare(a.cleanTitle, b.cleanTitle))
    }
    return course.modules
  })

  const DEFAULT_WIDTH = 360
  const MIN_WIDTH = 260
  const MAX_WIDTH = 850

  const savedWidth = Number(localStorage.getItem('sidebar_width'))
  let sidebarWidth = $state(
    savedWidth && !isNaN(savedWidth) && savedWidth >= MIN_WIDTH && savedWidth <= MAX_WIDTH
      ? savedWidth
      : DEFAULT_WIDTH
  )
  let isResizing = $state(false)

  function startResize(e: MouseEvent) {
    if (collapsed) return
    isResizing = true
    document.body.style.cursor = 'col-resize'
    document.body.style.userSelect = 'none'

    const startX = e.clientX
    const startW = sidebarWidth

    const onMouseMove = (moveEvent: MouseEvent) => {
      const delta = moveEvent.clientX - startX
      const maxW = Math.min(window.innerWidth * 0.75, MAX_WIDTH)
      const newWidth = Math.max(MIN_WIDTH, Math.min(startW + delta, maxW))
      sidebarWidth = Math.round(newWidth)
    }

    const onMouseUp = () => {
      isResizing = false
      document.body.style.cursor = ''
      document.body.style.userSelect = ''
      window.removeEventListener('mousemove', onMouseMove)
      window.removeEventListener('mouseup', onMouseUp)
      localStorage.setItem('sidebar_width', String(sidebarWidth))
    }

    window.addEventListener('mousemove', onMouseMove)
    window.addEventListener('mouseup', onMouseUp)
  }

  function resetWidth() {
    sidebarWidth = DEFAULT_WIDTH
    localStorage.setItem('sidebar_width', String(DEFAULT_WIDTH))
  }

  onDestroy(() => {
    document.body.style.cursor = ''
    document.body.style.userSelect = ''
  })

  async function handleChangeFolder() {
    const folderPath = await window.api.selectFolder()
    if (folderPath) {
      const newCourse = await courseStore.importCourse(folderPath)
      if (newCourse) {
        await courseStore.openCourse(newCourse.id, false)
      }
    }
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

  function isTargetAttachment(att: Attachment): boolean {
    if (!courseStore.targetExpandKey) return false
    const tNorm = courseStore.targetExpandKey.toLowerCase().replace(/\\/g, '/').trim()
    return (
      att.id === courseStore.targetExpandKey ||
      att.absolutePath.toLowerCase().replace(/\\/g, '/') === tNorm ||
      att.relativePath.toLowerCase().replace(/\\/g, '/') === tNorm
    )
  }

  let filteredCourseAttachments = $derived.by(() => {
    if (!course.attachments) return []
    if (!sidebarFilter.trim()) return course.attachments
    const q = sidebarFilter.toLowerCase().trim()
    return course.attachments.filter(
      (a) =>
        a.cleanTitle.toLowerCase().includes(q) ||
        a.filename.toLowerCase().includes(q) ||
        a.extension.toLowerCase().includes(q)
    )
  })

  async function handleOpenMaterial(att: Attachment) {
    courseStore.revealItem(att.absolutePath)
    onOpenResource?.(att.absolutePath)
    await window.api.openPath(att.absolutePath)
  }

  function handleShowInExplorer(att: Attachment) {
    window.api.openInExplorer(att.absolutePath)
  }

  let isEditingTitle = $state(false)
  let editCourseTitle = $state('')
  let isSavingTitle = $state(false)

  function startEditCourseTitle() {
    editCourseTitle = course.cleanTitle
    isEditingTitle = true
  }

  async function saveCourseTitle() {
    const trimmed = editCourseTitle.trim()
    if (!trimmed || trimmed === course.cleanTitle) {
      isEditingTitle = false
      return
    }
    isSavingTitle = true
    try {
      await courseStore.renameCourse(course.id, trimmed)
    } finally {
      isSavingTitle = false
      isEditingTitle = false
    }
  }

  function cancelEditCourseTitle() {
    isEditingTitle = false
  }

  function handleSidebarWheel(e: WheelEvent) {
    if (e.ctrlKey) {
      e.preventDefault()
      const delta = e.deltaY < 0 ? 10 : -10
      courseStore.setSidebarZoom(courseStore.sidebarZoom + delta)
    }
  }
</script>

<div
  class="shrink-0 relative border-r border-zinc-800 bg-zinc-900/60 flex flex-col select-none {
    isResizing ? 'transition-none select-none' : 'transition-[width] duration-200 ease-out'
  }"
  style="width: {collapsed ? '48px' : `${sidebarWidth}px`};"
>
  <!-- Header -->
  <div class="flex items-center justify-between px-3 py-2.5 border-b border-zinc-800/90 bg-zinc-900/75 backdrop-blur-sm">
    {#if !collapsed}
      <div class="flex items-center gap-2 truncate">
        <div class="p-1 rounded-md bg-indigo-500/15 border border-indigo-500/25">
          <Layers class="w-3.5 h-3.5 text-indigo-400 shrink-0" />
        </div>
        <h3 class="text-xs font-bold text-zinc-200 uppercase tracking-wider truncate">
          Conteúdo do Curso
        </h3>
      </div>
    {/if}
    <div class="flex items-center gap-1 {collapsed ? 'mx-auto' : ''}">
      {#if !collapsed}
        <button
          class="p-1.5 rounded-lg text-zinc-400 hover:text-indigo-400 hover:bg-zinc-800 transition-colors"
          title="Mudar pasta / selecionar outro curso"
          onclick={handleChangeFolder}
        >
          <FolderSync class="w-3.5 h-3.5" />
        </button>
      {/if}
      <button
        class="p-1.5 rounded-lg text-zinc-400 hover:text-zinc-200 hover:bg-zinc-800 transition-colors"
        title={collapsed ? 'Expandir currículo' : 'Recolher currículo'}
        onclick={() => (collapsed = !collapsed)}
      >
        {#if collapsed}
          <ChevronRight class="w-4 h-4" />
        {:else}
          <ChevronLeft class="w-4 h-4" />
        {/if}
      </button>
    </div>
  </div>

  <!-- Course Title Card with Rename in Workspace Sidebar -->
  {#if !collapsed}
    <div class="px-3 py-2 border-b border-zinc-800/80 bg-zinc-950/40">
      {#if isEditingTitle}
        <div class="flex items-center gap-1.5">
          <input
            bind:value={editCourseTitle}
            type="text"
            class="flex-1 bg-zinc-900 border border-indigo-500 rounded-lg px-2 py-1 text-xs font-semibold text-white focus:outline-none focus:ring-1 focus:ring-indigo-500"
            disabled={isSavingTitle}
            onkeydown={(e) => {
              if (e.key === 'Enter') saveCourseTitle()
              if (e.key === 'Escape') cancelEditCourseTitle()
            }}
          />
          <button
            class="p-1 bg-emerald-600 hover:bg-emerald-500 text-white rounded-md transition-colors shrink-0"
            title="Salvar nome"
            disabled={isSavingTitle}
            onclick={saveCourseTitle}
          >
            <Check class="w-3.5 h-3.5" />
          </button>
          <button
            class="p-1 bg-zinc-800 hover:bg-zinc-700 text-zinc-300 rounded-md transition-colors shrink-0"
            title="Cancelar"
            disabled={isSavingTitle}
            onclick={cancelEditCourseTitle}
          >
            <X class="w-3.5 h-3.5" />
          </button>
        </div>
        <p class="text-[10px] text-zinc-500 mt-1">Enter para salvar • Esc para cancelar</p>
      {:else}
        <div class="flex items-center justify-between gap-1 group/sidebar-title">
          <h2 class="text-xs font-bold text-zinc-100 line-clamp-2 leading-snug" title={course.cleanTitle}>
            {course.cleanTitle}
          </h2>
          <button
            class="p-1 text-zinc-500 hover:text-indigo-400 hover:bg-zinc-800/80 rounded opacity-0 group-hover/sidebar-title:opacity-100 transition-opacity shrink-0"
            title="Renomear curso"
            onclick={startEditCourseTitle}
          >
            <Pencil class="w-3 h-3" />
          </button>
        </div>
      {/if}
    </div>
  {/if}

  <!-- Search / Filter, Sort & Folder Zoom in Sidebar -->
  {#if !collapsed}
    <div class="px-2.5 py-2 border-b border-zinc-800/70 bg-zinc-950/50 shrink-0 space-y-1.5">
      <div class="flex items-center gap-1.5">
        <div class="relative flex-1 flex items-center">
          <Search class="w-3.5 h-3.5 text-zinc-500 absolute left-2.5 pointer-events-none" />
          <input
            bind:value={sidebarFilter}
            type="text"
            placeholder="Filtrar aulas e materiais..."
            class="w-full bg-zinc-900/90 border border-zinc-800 rounded-lg pl-8 pr-7 py-1 text-xs text-zinc-200 placeholder-zinc-500 focus:outline-none focus:border-indigo-500/60 transition-colors shadow-inner"
          />
          {#if sidebarFilter}
            <button
              class="absolute right-2 text-zinc-500 hover:text-zinc-300 text-xs p-0.5"
              onclick={() => (sidebarFilter = '')}
            >
              ✕
            </button>
          {/if}
        </div>

        <!-- Sort Mode Toggle (Original vs Alfabética) -->
        <button
          class="px-2 py-1 rounded-lg border text-xs flex items-center gap-1 shrink-0 transition-colors {
            sortMode === 'alphabetical'
              ? 'bg-indigo-600/20 border-indigo-500/40 text-indigo-300 hover:bg-indigo-600/30'
              : 'bg-zinc-900 border-zinc-800 text-zinc-400 hover:text-zinc-200 hover:bg-zinc-800/80'
          }"
          title={sortMode === 'alphabetical' ? 'Ordenação: Alfabética (A-Z) • Clique para estrutura original' : 'Ordenação: Estrutura Original • Clique para ordem alfabética (A-Z)'}
          onclick={toggleSortMode}
        >
          {#if sortMode === 'alphabetical'}
            <ArrowDownAZ class="w-3.5 h-3.5 text-indigo-400" />
            <span class="text-[10px] font-semibold">A-Z</span>
          {:else}
            <FolderTree class="w-3.5 h-3.5 text-zinc-400" />
            <span class="text-[10px] font-semibold">Original</span>
          {/if}
        </button>
      </div>

      <!-- Folder Zoom Bar -->
      <div class="flex items-center justify-between px-1 text-[10px] text-zinc-500">
        <span class="font-medium uppercase tracking-wider text-zinc-500">Tamanho das pastas</span>
        <div class="flex items-center gap-0.5 bg-zinc-900/90 border border-zinc-800 rounded-lg p-0.5">
          <button
            class="p-1 rounded text-zinc-400 hover:text-white hover:bg-zinc-800 disabled:opacity-35 transition-colors"
            title="Diminuir tamanho das pastas (Ctrl -)"
            disabled={courseStore.sidebarZoom <= 80}
            onclick={() => courseStore.setSidebarZoom(courseStore.sidebarZoom - 10)}
          >
            <ZoomOut class="w-3 h-3" />
          </button>
          <button
            class="px-1.5 py-0.5 rounded font-mono text-[10px] transition-colors min-w-[38px] text-center {
              courseStore.sidebarZoom !== 100
                ? 'text-indigo-300 font-semibold hover:bg-zinc-800'
                : 'text-zinc-400 hover:text-zinc-200 hover:bg-zinc-800'
            }"
            title="Clique para restaurar 100% (Ctrl 0)"
            onclick={() => courseStore.setSidebarZoom(100)}
          >
            {courseStore.sidebarZoom}%
          </button>
          <button
            class="p-1 rounded text-zinc-400 hover:text-white hover:bg-zinc-800 disabled:opacity-35 transition-colors"
            title="Aumentar tamanho das pastas (Ctrl +)"
            disabled={courseStore.sidebarZoom >= 160}
            onclick={() => courseStore.setSidebarZoom(courseStore.sidebarZoom + 10)}
          >
            <ZoomIn class="w-3 h-3" />
          </button>
        </div>
      </div>
    </div>
  {/if}

  <!-- Curriculum Content -->
  {#if !collapsed}
    <div
      class="flex-1 overflow-y-auto overflow-x-hidden p-2 mr-1.5 custom-sidebar-scrollbar"
      onwheel={handleSidebarWheel}
    >
      <div class="space-y-1 transition-all duration-150" style="zoom: {courseStore.sidebarZoom}%;">
      <!-- Course-Level Attachments (Files in the root of the course folder) -->
      {#if filteredCourseAttachments.length > 0}
        <div class="p-2.5 rounded-xl border border-zinc-800/80 bg-zinc-900/50 mb-2">
          <div class="px-1 py-1 text-[10px] font-semibold uppercase tracking-wider text-indigo-400 flex items-center gap-1 mb-1">
            <Paperclip class="w-3 h-3" />
            <span>Materiais Gerais ({filteredCourseAttachments.length})</span>
          </div>
          <div class="space-y-0.5">
            {#each filteredCourseAttachments as att (att.id)}
              {@const Icon = getIconForKind(att.kind)}
              {@const isTarget = isTargetAttachment(att)}
              <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
              <div
                class="flex items-center justify-between gap-2 px-2 py-1 rounded-lg text-xs hover:bg-zinc-800/60 cursor-pointer group text-zinc-300 transition-colors {
                  isTarget ? 'bg-indigo-950/70 border border-indigo-500/80 text-white shadow-sm ring-1 ring-indigo-400/50' : ''
                }"
                onclick={() => handleOpenMaterial(att)}
              >
                <div class="flex items-center gap-2 min-w-0 flex-1">
                  <Icon class="w-3.5 h-3.5 shrink-0 text-indigo-400" />
                  <span class="truncate group-hover:text-white {isTarget ? 'text-indigo-200 font-medium' : ''}">
                    {att.cleanTitle}
                  </span>
                </div>
                <div class="flex items-center gap-1 opacity-0 group-hover:opacity-100 transition-opacity">
                  <button
                    class="p-1 rounded text-zinc-400 hover:text-white"
                    title="Mostrar no Explorer"
                    onclick={(e) => {
                      e.stopPropagation()
                      handleShowInExplorer(att)
                    }}
                  >
                    <FolderOpen class="w-3 h-3" />
                  </button>
                  <button
                    class="p-1 rounded text-zinc-400 hover:text-indigo-300"
                    title="Abrir arquivo"
                    onclick={(e) => {
                      e.stopPropagation()
                      handleOpenMaterial(att)
                    }}
                  >
                    <ExternalLink class="w-3 h-3" />
                  </button>
                </div>
              </div>
            {/each}
          </div>
        </div>
      {/if}

      <!-- Modules List -->
      {#each sortedModules as mod (mod.id)}
        <ModuleAccordion
          module={mod}
          {activeLessonId}
          {mpcActiveLessonId}
          {mpcActiveFilePath}
          filterText={sidebarFilter}
          {sortMode}
          {onSelectLesson}
          {onPlayLesson}
          {onToggleComplete}
          {onOpenResource}
        />
      {/each}
      </div>
    </div>
  {/if}

  <!-- Resizer Handle (Splitter - centered on border, away from scrollbar) -->
  {#if !collapsed}
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div
      class="absolute top-0 -right-1 bottom-0 w-2 cursor-col-resize hover:bg-indigo-500/50 active:bg-indigo-500/70 transition-colors z-20 group/resizer flex items-center justify-center select-none"
      title="Arraste para redimensionar a largura da coluna (duplo clique para restaurar 360px)"
      onmousedown={(e) => {
        e.preventDefault()
        startResize(e)
      }}
      ondblclick={(e) => {
        e.preventDefault()
        resetWidth()
      }}
    >
      <div
        class="w-0.5 h-8 bg-zinc-600/70 rounded-full transition-all opacity-0 group-hover/resizer:opacity-100 group-hover/resizer:bg-indigo-400 group-hover/resizer:h-12"
      ></div>
    </div>
  {/if}

  <!-- Transparent overlay during resize to capture mouse events smoothly across any iframe/video -->
  {#if isResizing}
    <div class="fixed inset-0 z-50 cursor-col-resize select-none"></div>
  {/if}
</div>

<style>
  .custom-sidebar-scrollbar::-webkit-scrollbar {
    width: 6px;
  }
  .custom-sidebar-scrollbar::-webkit-scrollbar-track {
    background: transparent;
  }
  .custom-sidebar-scrollbar::-webkit-scrollbar-thumb {
    background: rgba(113, 113, 122, 0.4);
    border-radius: 9999px;
  }
  .custom-sidebar-scrollbar::-webkit-scrollbar-thumb:hover {
    background: rgba(161, 161, 170, 0.7);
  }
</style>
