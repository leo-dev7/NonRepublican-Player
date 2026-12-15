<script lang="ts">
  import { onMount, onDestroy } from 'svelte'
  import {
    Search,
    Library,
    LayoutGrid,
    List,
    ArrowUpDown,
    CheckCircle2,
    Clock,
    ZoomIn,
    ZoomOut
  } from 'lucide-svelte'
  import { useCourseStore } from './stores/courseStore'
  import { useMpcStore } from './stores/mpcStore'
  import { useSettingsStore } from './stores/settingsStore'
  import TitleBar from './components/common/TitleBar.svelte'
  import DropZoneOverlay from './components/common/DropZoneOverlay.svelte'
  import CommandPalette from './components/common/CommandPalette.svelte'
  import SettingsModal from './components/settings/SettingsModal.svelte'
  import HeroContinueCard from './components/dashboard/HeroContinueCard.svelte'
  import RecentCoursesList from './components/dashboard/RecentCoursesList.svelte'
  import CourseCard from './components/dashboard/CourseCard.svelte'
  import CourseListItem from './components/dashboard/CourseListItem.svelte'
  import ImportFolderCard from './components/dashboard/ImportFolderCard.svelte'
  import LiveSyncTopBar from './components/workspace/LiveSyncTopBar.svelte'
  import CurriculumSidebar from './components/workspace/CurriculumSidebar.svelte'
  import VideoPlayer from './components/workspace/VideoPlayer.svelte'
  import ResourceReader from './components/workspace/ResourceReader.svelte'

  const courseStore = useCourseStore()
  const mpcStore = useMpcStore()
  const settingsStore = useSettingsStore()

  let showCommandPalette = $state(false)
  let showSettings = $state(false)
  let isDragging = $state(false)
  let showMaterials = $state(false)
  let selectedResourcePath = $state<string | null>(null)
  let librarySearch = $state('')
  let activeFilter = $state<'all' | 'in_progress' | 'completed' | 'recent'>('all')
  let sortBy = $state<'recent' | 'name' | 'progress' | 'duration'>('recent')
  let viewMode = $state<'grid' | 'list'>(() => {
    try {
      return (localStorage.getItem('nada_dashboard_view_mode') as 'grid' | 'list') || 'grid'
    } catch {
      return 'grid'
    }
  })

  function setViewMode(mode: 'grid' | 'list') {
    viewMode = mode
    try {
      localStorage.setItem('nada_dashboard_view_mode', mode)
    } catch {}
  }

  let totalCourses = $derived(courseStore.courses.length)

  let totalLessonsCompleted = $derived(
    courseStore.courses.reduce((sum, c) => sum + (c.completedLessonsCount || 0), 0)
  )

  let totalLessonsCount = $derived(
    courseStore.courses.reduce((sum, c) => sum + (c.totalLessonsCount || 0), 0)
  )

  let totalDurationMs = $derived(
    courseStore.courses.reduce((sum, c) => sum + (c.totalDurationMs || 0), 0)
  )

  let inProgressCount = $derived(
    courseStore.courses.filter(
      (c) => c.completedLessonsCount > 0 && c.completedLessonsCount < c.totalLessonsCount
    ).length
  )

  let completedCount = $derived(
    courseStore.courses.filter(
      (c) => c.totalLessonsCount > 0 && c.completedLessonsCount >= c.totalLessonsCount
    ).length
  )

  let filteredLibraryCourses = $derived.by(() => {
    let list = [...courseStore.courses]

    // 1. Filter by search query
    if (librarySearch.trim()) {
      const q = librarySearch.toLowerCase().trim()
      list = list.filter(
        (c) =>
          c.cleanTitle.toLowerCase().includes(q) ||
          c.title.toLowerCase().includes(q) ||
          c.rootPath.toLowerCase().includes(q)
      )
    }

    // 2. Filter by status / tab
    if (activeFilter === 'in_progress') {
      list = list.filter(
        (c) => c.completedLessonsCount > 0 && c.completedLessonsCount < c.totalLessonsCount
      )
    } else if (activeFilter === 'completed') {
      list = list.filter(
        (c) => c.totalLessonsCount > 0 && c.completedLessonsCount >= c.totalLessonsCount
      )
    } else if (activeFilter === 'recent') {
      const recentIds = new Set(courseStore.recentCourses.map((r) => r.id))
      list = list.filter((c) => recentIds.has(c.id))
    }

    // 3. Sort
    list.sort((a, b) => {
      if (sortBy === 'name') {
        return a.cleanTitle.localeCompare(b.cleanTitle, undefined, { numeric: true })
      }
      if (sortBy === 'progress') {
        const progA = a.totalLessonsCount > 0 ? a.completedLessonsCount / a.totalLessonsCount : 0
        const progB = b.totalLessonsCount > 0 ? b.completedLessonsCount / b.totalLessonsCount : 0
        return progB - progA
      }
      if (sortBy === 'duration') {
        return (b.totalDurationMs || 0) - (a.totalDurationMs || 0)
      }
      // default: 'recent'
      const timeA = new Date(a.lastAccessedAt || a.createdAt || 0).getTime()
      const timeB = new Date(b.lastAccessedAt || b.createdAt || 0).getTime()
      return timeB - timeA
    })

    return list
  })

  let totalAvailableMaterialsCount = $derived.by(() => {
    let count = 0
    if (courseStore.activeLesson?.attachments) {
      count += courseStore.activeLesson.attachments.length
    }
    if (courseStore.activeModule?.attachments) {
      count += courseStore.activeModule.attachments.length
    }
    if (courseStore.activeCourse?.attachments) {
      count += courseStore.activeCourse.attachments.length
    }
    return count
  })

  let unwatchWatcher: (() => void) | null = null

  onMount(async () => {
    window.addEventListener('keydown', handleKeydown)
    mpcStore.startListening()

    await settingsStore.load()
    await courseStore.loadCourses()

    unwatchWatcher = window.api.onWatcherChanged(async (courseId: string) => {
      if (courseStore.activeCourse?.id === courseId) {
        await courseStore.refreshActiveCourse()
      }
    })
  })

  onDestroy(() => {
    mpcStore.stopListening()
    if (unwatchWatcher) unwatchWatcher()
    window.removeEventListener('keydown', handleKeydown)
  })

  function handleKeydown(e: KeyboardEvent) {
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
      e.preventDefault()
      showCommandPalette = !showCommandPalette
    }
    if (e.ctrlKey || e.metaKey) {
      if (e.key === '+' || e.key === '=' || e.code === 'NumpadAdd') {
        e.preventDefault()
        if (courseStore.view === 'workspace') {
          courseStore.setSidebarZoom(courseStore.sidebarZoom + 10)
        } else {
          courseStore.setDashboardZoom(courseStore.dashboardZoom + 10)
        }
      } else if (e.key === '-' || e.code === 'NumpadSubtract') {
        e.preventDefault()
        if (courseStore.view === 'workspace') {
          courseStore.setSidebarZoom(courseStore.sidebarZoom - 10)
        } else {
          courseStore.setDashboardZoom(courseStore.dashboardZoom - 10)
        }
      } else if (e.key === '0' || e.code === 'Numpad0') {
        e.preventDefault()
        if (courseStore.view === 'workspace') {
          courseStore.setSidebarZoom(100)
        } else {
          courseStore.setDashboardZoom(100)
        }
      }
    }
    if (e.key === 'Escape') {
      showCommandPalette = false
      showSettings = false
    }
  }

  async function handleDrop(e: DragEvent) {
    isDragging = false
    e.preventDefault()
    const files = e.dataTransfer?.files
    if (!files || files.length === 0) return
    const item = files[0]
    const folderPath = (item as any).path
    if (folderPath) {
      const course = await courseStore.importCourse(folderPath)
      if (course) {
        await courseStore.openCourse(course.id)
      }
    }
  }

  function handleDragOver(e: DragEvent) {
    e.preventDefault()
    isDragging = true
  }

  function handleDragLeave(e: DragEvent) {
    if (!e.relatedTarget) {
      isDragging = false
    }
  }

  function openResource(path: string) {
    selectedResourcePath = path
    showMaterials = true
    courseStore.revealItem(path)
  }

  async function handlePlayLessonFromPalette(lessonId: string, courseId: string) {
    showCommandPalette = false
    if (courseStore.activeCourse?.id !== courseId) {
      await courseStore.openCourse(courseId, false)
    }
    courseStore.revealItem(lessonId)
    await courseStore.playLesson(lessonId)
  }

  async function handleOpenMaterialFromPalette(resourcePath: string, courseId: string) {
    showCommandPalette = false
    if (courseStore.activeCourse?.id !== courseId) {
      await courseStore.openCourse(courseId, false)
    }
    courseStore.revealItem(resourcePath)
    openResource(resourcePath)
    await window.api.openPath(resourcePath)
  }

  function handleSnapAssist() {
    window.api.snapAssist()
  }

  function handleOpenVscode(path: string) {
    window.api.openInVSCode(path)
  }

  function handleOpenExplorer(path: string) {
    window.api.openInExplorer(path)
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  class="h-screen w-screen flex flex-col overflow-hidden bg-surface text-zinc-100 select-none font-sans"
  ondrop={handleDrop}
  ondragover={handleDragOver}
  ondragleave={handleDragLeave}
>
  <TitleBar
    mpcConnected={mpcStore.isConnected}
    mpcState={mpcStore.state.state}
    onOpenCommandPalette={() => (showCommandPalette = true)}
    onOpenSettings={() => (showSettings = true)}
    onGoDashboard={() => courseStore.goToDashboard()}
    onOpenCourse={(id) => courseStore.openCourse(id, false)}
  />

  <!-- Dashboard View -->
  {#if courseStore.view === 'dashboard'}
    <div class="flex-1 overflow-y-auto px-4 sm:px-6 md:px-8 py-6 relative">
      <!-- Subtle ambient top gradient glow -->
      <div class="pointer-events-none absolute top-0 left-1/2 -translate-x-1/2 w-[780px] h-[280px] bg-indigo-600/[0.06] blur-3xl rounded-full"></div>
      <div class="max-w-7xl mx-auto space-y-7 pb-12 relative z-10">
        <!-- Dashboard Top Welcome & Stats Bar -->
        <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-4">
          <div>
            <h1 class="text-xl sm:text-2xl font-extrabold text-white tracking-tight flex items-center gap-2">
              <span>Seus Cursos</span>
              {#if totalCourses > 0}
                <span class="text-xs font-semibold px-2.5 py-0.5 rounded-full bg-indigo-500/15 text-indigo-300 border border-indigo-500/25 font-mono">
                  {totalCourses} {totalCourses === 1 ? 'pasta catalogada' : 'pastas catalogadas'}
                </span>
              {/if}
            </h1>
            <p class="text-xs text-zinc-400 mt-0.5">
              Ambiente de estudo local sincronizado com MPC-HC
            </p>
          </div>

          <!-- Quick Stats Pills -->
          {#if totalCourses > 0}
            <div class="flex flex-wrap items-center gap-2 text-xs">
              <div class="flex items-center gap-1.5 px-3 py-1.5 rounded-xl bg-zinc-900/90 border border-zinc-800 text-zinc-300 shadow-sm">
                <CheckCircle2 class="w-3.5 h-3.5 text-emerald-400" />
                <span class="font-medium">{totalLessonsCompleted} / {totalLessonsCount}</span>
                <span class="text-zinc-500 text-[11px]">aulas</span>
              </div>
              {#if totalDurationMs > 0}
                <div class="flex items-center gap-1.5 px-3 py-1.5 rounded-xl bg-zinc-900/90 border border-zinc-800 text-zinc-300 shadow-sm font-mono">
                  <Clock class="w-3.5 h-3.5 text-indigo-400" />
                  <span>{Math.round(totalDurationMs / 3600000)}h de conteúdo</span>
                </div>
              {/if}
            </div>
          {/if}
        </div>

        <!-- Hero Card (Continuar de onde parou) -->
        <HeroContinueCard
          onResume={(id, lessonId, autoPlay) => courseStore.openCourse(id, autoPlay !== false, lessonId)}
        />

        <!-- Seção 1: Cursos Recentes (Acesso Rápido Shelf Compacto) -->
        <RecentCoursesList
          onOpenCourse={(id, autoPlay) => courseStore.openCourse(id, autoPlay)}
        />

        <!-- Seção 2: Biblioteca Completa (Com Toolbar Moderna, Filtros, Busca, Sort e Alternância Grid/Lista) -->
        <section class="space-y-4 pt-1">
          <!-- Toolbar Header -->
          <div class="flex flex-col md:flex-row md:items-center justify-between gap-4 pb-3 border-b border-zinc-800/80">
            <!-- Filter Pills (Tabs) -->
            <div class="flex flex-wrap items-center gap-1.5">
              <button
                class="px-3 py-1.5 rounded-xl text-xs font-semibold transition-all flex items-center gap-1.5 {activeFilter === 'all'
                  ? 'bg-indigo-600 text-white shadow-md shadow-indigo-600/20'
                  : 'bg-zinc-900/80 hover:bg-zinc-800 text-zinc-400 hover:text-zinc-200 border border-zinc-800'}"
                onclick={() => (activeFilter = 'all')}
              >
                <span>Todos</span>
                <span class="px-1.5 py-0.2 rounded-full text-[10px] {activeFilter === 'all' ? 'bg-indigo-700 text-white' : 'bg-zinc-800 text-zinc-400'} font-mono">
                  {totalCourses}
                </span>
              </button>

              <button
                class="px-3 py-1.5 rounded-xl text-xs font-semibold transition-all flex items-center gap-1.5 {activeFilter === 'in_progress'
                  ? 'bg-indigo-600 text-white shadow-md shadow-indigo-600/20'
                  : 'bg-zinc-900/80 hover:bg-zinc-800 text-zinc-400 hover:text-zinc-200 border border-zinc-800'}"
                onclick={() => (activeFilter = 'in_progress')}
              >
                <span>Em Andamento</span>
                {#if inProgressCount > 0}
                  <span class="px-1.5 py-0.2 rounded-full text-[10px] {activeFilter === 'in_progress' ? 'bg-indigo-700 text-white' : 'bg-zinc-800 text-indigo-400'} font-mono">
                    {inProgressCount}
                  </span>
                {/if}
              </button>

              <button
                class="px-3 py-1.5 rounded-xl text-xs font-semibold transition-all flex items-center gap-1.5 {activeFilter === 'completed'
                  ? 'bg-indigo-600 text-white shadow-md shadow-indigo-600/20'
                  : 'bg-zinc-900/80 hover:bg-zinc-800 text-zinc-400 hover:text-zinc-200 border border-zinc-800'}"
                onclick={() => (activeFilter = 'completed')}
              >
                <span>Concluídos</span>
                {#if completedCount > 0}
                  <span class="px-1.5 py-0.2 rounded-full text-[10px] {activeFilter === 'completed' ? 'bg-indigo-700 text-white' : 'bg-zinc-800 text-emerald-400'} font-mono">
                    {completedCount}
                  </span>
                {/if}
              </button>

              {#if courseStore.recentCourses.length > 0}
                <button
                  class="px-3 py-1.5 rounded-xl text-xs font-semibold transition-all flex items-center gap-1.5 {activeFilter === 'recent'
                    ? 'bg-indigo-600 text-white shadow-md shadow-indigo-600/20'
                    : 'bg-zinc-900/80 hover:bg-zinc-800 text-zinc-400 hover:text-zinc-200 border border-zinc-800'}"
                  onclick={() => (activeFilter = 'recent')}
                >
                  <span>Recentes</span>
                  <span class="px-1.5 py-0.2 rounded-full text-[10px] {activeFilter === 'recent' ? 'bg-indigo-700 text-white' : 'bg-zinc-800 text-amber-400'} font-mono">
                    {courseStore.recentCourses.length}
                  </span>
                </button>
              {/if}
            </div>

            <!-- Right Controls: Search + Sort Dropdown + View Toggle + Import -->
            <div class="flex flex-wrap items-center gap-2.5">
              <!-- Search Input -->
              <div class="relative flex items-center w-full sm:w-56 md:w-64">
                <Search class="w-3.5 h-3.5 text-zinc-500 absolute left-2.5 pointer-events-none" />
                <input
                  bind:value={librarySearch}
                  type="text"
                  placeholder="Buscar curso por nome..."
                  class="w-full bg-zinc-900 border border-zinc-800 rounded-xl pl-8 pr-7 py-1.5 text-xs text-zinc-200 placeholder-zinc-500 focus:outline-none focus:border-indigo-500/60 transition-colors shadow-inner"
                />
                {#if librarySearch}
                  <button
                    class="absolute right-2 text-zinc-500 hover:text-zinc-300 text-xs p-0.5"
                    onclick={() => (librarySearch = '')}
                  >
                    ✕
                  </button>
                {/if}
              </div>

              <!-- Sort Dropdown -->
              <div class="relative flex items-center">
                <select
                  bind:value={sortBy}
                  class="bg-zinc-900 border border-zinc-800 rounded-xl px-2.5 py-1.5 text-xs text-zinc-300 focus:outline-none focus:border-indigo-500/60 transition-colors cursor-pointer appearance-none pr-7 shadow-inner"
                >
                  <option value="recent">Mais Recentes</option>
                  <option value="name">Nome (A-Z)</option>
                  <option value="progress">Maior Progresso</option>
                  <option value="duration">Maior Duração</option>
                </select>
                <ArrowUpDown class="w-3 h-3 text-zinc-500 absolute right-2 pointer-events-none" />
              </div>

              <!-- Folder Zoom Control (Dashboard) -->
              <div
                class="flex items-center rounded-xl border border-zinc-800 bg-zinc-900/90 p-0.5 shadow-inner"
                title="Zoom das pastas de cursos (Ctrl +/-)"
              >
                <button
                  class="p-1.5 rounded-lg text-zinc-400 hover:text-white hover:bg-zinc-800 disabled:opacity-35 transition-colors"
                  title="Diminuir tamanho das pastas (Ctrl -)"
                  disabled={courseStore.dashboardZoom <= 80}
                  onclick={() => courseStore.setDashboardZoom(courseStore.dashboardZoom - 10)}
                >
                  <ZoomOut class="w-3.5 h-3.5" />
                </button>
                <button
                  class="px-1.5 py-0.5 rounded-md font-mono text-[10px] min-w-[38px] text-center transition-colors {
                    courseStore.dashboardZoom !== 100
                      ? 'text-indigo-300 font-semibold hover:bg-zinc-800'
                      : 'text-zinc-400 hover:text-zinc-200 hover:bg-zinc-800'
                  }"
                  title="Restaurar tamanho padrão 100% (Ctrl 0)"
                  onclick={() => courseStore.setDashboardZoom(100)}
                >
                  {courseStore.dashboardZoom}%
                </button>
                <button
                  class="p-1.5 rounded-lg text-zinc-400 hover:text-white hover:bg-zinc-800 disabled:opacity-35 transition-colors"
                  title="Aumentar tamanho das pastas (Ctrl +)"
                  disabled={courseStore.dashboardZoom >= 150}
                  onclick={() => courseStore.setDashboardZoom(courseStore.dashboardZoom + 10)}
                >
                  <ZoomIn class="w-3.5 h-3.5" />
                </button>
              </div>

              <!-- View Mode Toggle (Grid vs List) -->
              <div class="flex items-center rounded-xl border border-zinc-800 bg-zinc-900/90 p-0.5 shadow-inner">
                <button
                  class="p-1.5 rounded-lg transition-colors {viewMode === 'grid'
                    ? 'bg-zinc-800 text-indigo-400 shadow-sm'
                    : 'text-zinc-500 hover:text-zinc-300'}"
                  title="Visualização em Grid de Cards"
                  onclick={() => setViewMode('grid')}
                >
                  <LayoutGrid class="w-3.5 h-3.5" />
                </button>
                <button
                  class="p-1.5 rounded-lg transition-colors {viewMode === 'list'
                    ? 'bg-zinc-800 text-indigo-400 shadow-sm'
                    : 'text-zinc-500 hover:text-zinc-300'}"
                  title="Visualização em Lista Compacta"
                  onclick={() => setViewMode('list')}
                >
                  <List class="w-3.5 h-3.5" />
                </button>
              </div>

              <!-- Import Button -->
              <ImportFolderCard onImported={(id) => courseStore.openCourse(id, false)} />
            </div>
          </div>

          <!-- Courses Display Area -->
          {#if courseStore.isLoading}
            <div class="text-center py-16 text-zinc-500 text-sm flex flex-col items-center gap-2">
              <div class="w-6 h-6 border-2 border-indigo-500 border-t-transparent rounded-full animate-spin"></div>
              <span>Carregando biblioteca...</span>
            </div>
          {:else if courseStore.courses.length === 0}
            <!-- Empty state when no courses added yet -->
            <div
              class="text-center py-20 px-4 rounded-2xl border-2 border-dashed border-zinc-800 bg-zinc-900/30 text-zinc-500 space-y-4"
            >
              <div class="text-5xl">📚</div>
              <div>
                <p class="text-base font-semibold text-zinc-200">Nenhum curso adicionado ainda</p>
                <p class="text-xs text-zinc-400 mt-1 max-w-md mx-auto">
                  Arraste uma pasta de curso do Windows Explorer para qualquer lugar da janela ou clique no botão "Importar Pasta" acima.
                </p>
              </div>
            </div>
          {:else if filteredLibraryCourses.length === 0}
            <!-- Filter returned 0 results -->
            <div
              class="text-center py-16 px-4 rounded-2xl border border-zinc-800 bg-zinc-900/20 text-zinc-400 space-y-3"
            >
              <p class="text-sm font-semibold text-zinc-200">
                Nenhum curso encontrado {librarySearch ? `para "${librarySearch}"` : 'com esse filtro'}
              </p>
              <button
                class="px-3 py-1.5 text-xs text-indigo-400 hover:text-indigo-300 bg-zinc-800/80 rounded-lg border border-zinc-700/60 transition-colors"
                onclick={() => {
                  librarySearch = ''
                  activeFilter = 'all'
                }}
              >
                Limpar filtros de busca
              </button>
            </div>
          {:else}
            <!-- Responsive Grid or Compact List View -->
            <div style="zoom: {courseStore.dashboardZoom}%;" class="transition-all duration-150">
              {#if viewMode === 'grid'}
                <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4 2xl:grid-cols-5 gap-4">
                  {#each filteredLibraryCourses as course (course.id)}
                    <CourseCard
                      {course}
                      onOpen={() => courseStore.openCourse(course.id, false)}
                      onDelete={() => courseStore.deleteCourse(course.id)}
                    />
                  {/each}
                </div>
              {:else}
                <div class="space-y-2">
                  {#each filteredLibraryCourses as course (course.id)}
                    <CourseListItem
                      {course}
                      onOpen={() => courseStore.openCourse(course.id, false)}
                      onDelete={() => courseStore.deleteCourse(course.id)}
                    />
                  {/each}
                </div>
              {/if}
            </div>
          {/if}
        </section>
      </div>
    </div>

  <!-- Course Workspace View -->
  {:else if courseStore.view === 'workspace' && courseStore.activeCourse}
    <div class="flex-1 flex flex-col overflow-hidden">
      <LiveSyncTopBar
        course={courseStore.activeCourse}
        lesson={courseStore.activeLesson}
        onSnapAssist={handleSnapAssist}
        onOpenVscode={() => handleOpenVscode(courseStore.activeCourse!.rootPath)}
        onOpenExplorer={() => handleOpenExplorer(courseStore.activeCourse!.rootPath)}
      />

      <div class="flex-1 flex overflow-hidden">
        <CurriculumSidebar
          course={courseStore.activeCourse}
          activeLessonId={courseStore.activeLessonId}
          mpcActiveLessonId={mpcStore.state.activeLessonId}
          mpcActiveFilePath={mpcStore.state.activeFilePath}
          onSelectLesson={(id) => courseStore.playLesson(id)}
          onPlayLesson={(id) => courseStore.playLesson(id)}
          onToggleComplete={(id, val) => courseStore.markLessonComplete(id, val)}
          onOpenResource={openResource}
        />

        <!-- Center / Right: Video Player (Hero) + Collapsible Materials Panel -->
        <div class="flex-1 flex flex-col overflow-hidden bg-black">
          <!-- Video Player is always displayed when activeLesson is selected -->
          <div class="flex-1 overflow-hidden relative flex flex-col bg-black">
            {#if courseStore.activeLesson}
              <VideoPlayer
                course={courseStore.activeCourse}
                lesson={courseStore.activeLesson}
                mpcConnected={mpcStore.isConnected}
                onPlayNext={() => courseStore.playNextLesson()}
                onOpenMpc={() => courseStore.playInMpc()}
              />
            {:else}
              <div class="flex-1 flex flex-col items-center justify-center text-zinc-500 gap-3">
                <div class="text-4xl">🎬</div>
                <p class="text-sm">Selecione uma aula no currículo à esquerda para começar a assistir</p>
              </div>
            {/if}
          </div>

          <!-- Bottom Collapsible Materials / Code Reader -->
          {#if totalAvailableMaterialsCount > 0}
            <div
              class="border-t border-zinc-800 bg-zinc-950 flex flex-col shrink-0 transition-all duration-200 {showMaterials ? 'h-64' : 'h-9'}"
            >
              <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
              <div
                class="flex items-center justify-between px-4 py-2 border-b border-zinc-800/80 bg-zinc-900/80 cursor-pointer select-none"
                onclick={() => (showMaterials = !showMaterials)}
              >
                <div class="flex items-center gap-2">
                  <span class="text-xs font-semibold text-zinc-300 uppercase tracking-wider">
                    Materiais de Apoio & Arquivos de Código
                  </span>
                  <span class="px-1.5 py-0.2 bg-zinc-800 text-[10px] rounded-full text-indigo-400 font-mono">
                    {totalAvailableMaterialsCount}
                  </span>
                </div>
                <button class="text-xs text-zinc-400 hover:text-zinc-200 font-medium">
                  {showMaterials ? 'Recolher Painel' : 'Expandir Materiais'}
                </button>
              </div>
              {#if showMaterials}
                <div class="flex-1 overflow-hidden">
                  <ResourceReader
                    course={courseStore.activeCourse}
                    lesson={courseStore.activeLesson}
                    selectedPath={selectedResourcePath}
                  />
                </div>
              {/if}
            </div>
          {/if}
        </div>
      </div>
    </div>
  {/if}

  <!-- Drag & Drop Overlay -->
  <DropZoneOverlay visible={isDragging} />

  <!-- Command Palette (Ctrl+K) -->
  {#if showCommandPalette}
    <CommandPalette
      onClose={() => (showCommandPalette = false)}
      onOpenCourse={(id) => {
        showCommandPalette = false
        courseStore.openCourse(id, false)
      }}
      onPlayLesson={handlePlayLessonFromPalette}
      onOpenMaterial={handleOpenMaterialFromPalette}
    />
  {/if}

  <!-- Settings Modal -->
  {#if showSettings}
    <SettingsModal onClose={() => (showSettings = false)} />
  {/if}
</div>
