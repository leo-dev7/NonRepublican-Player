import type { Course, Lesson, Module, CourseListEntry } from '@shared/types/course'

export type AppView = 'dashboard' | 'workspace'
export type PlayerMode = 'mpc' | 'embedded'

function findLessonRecursive(modules: Module[], lessonId: string): Lesson | null {
  for (const mod of modules) {
    const found = mod.lessons.find((l) => l.id === lessonId)
    if (found) return found
    if (mod.subModules && mod.subModules.length > 0) {
      const sub = findLessonRecursive(mod.subModules, lessonId)
      if (sub) return sub
    }
  }
  return null
}

function findModuleRecursive(modules: Module[], moduleId: string): Module | null {
  for (const mod of modules) {
    if (mod.id === moduleId) return mod
    if (mod.subModules && mod.subModules.length > 0) {
      const sub = findModuleRecursive(mod.subModules, moduleId)
      if (sub) return sub
    }
  }
  return null
}

function getAllLessonsRecursive(modules: Module[]): Lesson[] {
  const list: Lesson[] = []
  for (const mod of modules) {
    list.push(...mod.lessons)
    if (mod.subModules && mod.subModules.length > 0) {
      list.push(...getAllLessonsRecursive(mod.subModules))
    }
  }
  return list
}

function getFirstLessonRecursive(modules: Module[]): Lesson | null {
  for (const mod of modules) {
    if (mod.lessons && mod.lessons.length > 0) {
      return mod.lessons[0]
    }
    if (mod.subModules && mod.subModules.length > 0) {
      const found = getFirstLessonRecursive(mod.subModules)
      if (found) return found
    }
  }
  return null
}

export class CourseStore {
  courses = $state<Course[]>([])
  recentCourses = $state<CourseListEntry[]>([])
  activeCourse = $state<Course | null>(null)
  activeLessonId = $state<string | null>(null)
  activeNoteContent = $state('')
  isSavingNote = $state(false)
  lastNoteSavedAt = $state<Date | null>(null)
  view = $state<AppView>('dashboard')
  isLoading = $state(false)
  searchQuery = $state('')
  targetExpandKey = $state<string | null>(null)
  playerMode = $state<PlayerMode>('mpc')
  embeddedPlayRequestCounter = $state(0)
  sidebarZoom = $state<number>(100)
  dashboardZoom = $state<number>(100)
  private noteSaveTimeout: ReturnType<typeof setTimeout> | null = null

  constructor() {
    this.restoreCache()
  }

  private restoreCache() {
    try {
      const savedMode = localStorage.getItem('nada_player_mode')
      if (savedMode === 'embedded' || savedMode === 'mpc') {
        this.playerMode = savedMode
      }
      const savedSidebarZoom = Number(localStorage.getItem('nada_sidebar_zoom'))
      if (savedSidebarZoom && !isNaN(savedSidebarZoom) && savedSidebarZoom >= 80 && savedSidebarZoom <= 160) {
        this.sidebarZoom = savedSidebarZoom
      }
      const savedDashZoom = Number(localStorage.getItem('nada_dashboard_zoom'))
      if (savedDashZoom && !isNaN(savedDashZoom) && savedDashZoom >= 80 && savedDashZoom <= 150) {
        this.dashboardZoom = savedDashZoom
      }
      const cached = localStorage.getItem('nada_cached_courses_catalog')
      if (cached) {
        const parsed = JSON.parse(cached)
        if (Array.isArray(parsed) && parsed.length > 0) {
          this.courses = parsed
        }
      }
      const cachedRecent = localStorage.getItem('nada_cached_recent_courses')
      if (cachedRecent) {
        const parsedRecent = JSON.parse(cachedRecent)
        if (Array.isArray(parsedRecent) && parsedRecent.length > 0) {
          this.recentCourses = parsedRecent
        }
      }
    } catch {}
  }

  private syncCache() {
    try {
      localStorage.setItem('nada_cached_courses_catalog', JSON.stringify(this.courses))
      localStorage.setItem('nada_cached_recent_courses', JSON.stringify(this.recentCourses))
    } catch {}
  }

  revealItem(target: string) {
    this.targetExpandKey = target
  }

  setPlayerMode(mode: PlayerMode) {
    this.playerMode = mode
    try {
      localStorage.setItem('nada_player_mode', mode)
    } catch {}
  }

  setSidebarZoom(zoom: number) {
    const clamped = Math.max(80, Math.min(160, Math.round(zoom)))
    this.sidebarZoom = clamped
    try {
      localStorage.setItem('nada_sidebar_zoom', String(clamped))
    } catch {}
  }

  setDashboardZoom(zoom: number) {
    const clamped = Math.max(80, Math.min(150, Math.round(zoom)))
    this.dashboardZoom = clamped
    try {
      localStorage.setItem('nada_dashboard_zoom', String(clamped))
    } catch {}
  }

  get allLessons(): Lesson[] {
    if (!this.activeCourse) return []
    return getAllLessonsRecursive(this.activeCourse.modules)
  }

  get lessonsMap(): Map<string, Lesson> {
    const map = new Map<string, Lesson>()
    for (const l of this.allLessons) {
      map.set(l.id, l)
    }
    return map
  }

  get modulesMap(): Map<string, Module> {
    const map = new Map<string, Module>()
    function indexModules(mods: Module[]) {
      for (const m of mods) {
        map.set(m.id, m)
        if (m.subModules && m.subModules.length > 0) {
          indexModules(m.subModules)
        }
      }
    }
    if (this.activeCourse) {
      indexModules(this.activeCourse.modules)
    }
    return map
  }

  get activeLesson(): Lesson | null {
    if (!this.activeLessonId) return null
    return this.lessonsMap.get(this.activeLessonId) || null
  }

  get activeModule(): Module | null {
    if (!this.activeLesson) return null
    return this.modulesMap.get(this.activeLesson.moduleId) || null
  }

  get courseProgress(): number {
    if (!this.activeCourse) return 0
    const total = this.activeCourse.totalLessonsCount
    if (total === 0) return 0
    return Math.round((this.activeCourse.completedLessonsCount / total) * 100)
  }

  get filteredCourses(): Course[] {
    if (!this.searchQuery) return this.courses
    const q = this.searchQuery.toLowerCase()
    return this.courses.filter(
      (c) => c.cleanTitle.toLowerCase().includes(q) || c.title.toLowerCase().includes(q)
    )
  }

  async loadRecentCourses() {
    try {
      const recent = await window.api.getRecentCourses()
      if (Array.isArray(recent)) {
        this.recentCourses = recent
        this.syncCache()
      }
    } catch (e) {
      console.error('Failed to load recent courses:', e)
    }
  }

  async loadCourses() {
    // Instant 0ms display if cache is available
    if (this.courses.length === 0) {
      this.isLoading = true
    }

    try {
      const [recent, all] = await Promise.all([
        window.api.getRecentCourses().catch(() => []),
        window.api.getAllCourses().catch(() => [])
      ])

      if (Array.isArray(recent) && recent.length > 0) {
        this.recentCourses = recent
      }
      if (Array.isArray(all)) {
        this.courses = all
      }
      this.syncCache()
    } catch (e) {
      console.error('Failed to load courses:', e)
    } finally {
      this.isLoading = false
    }
  }

  async importCourse(folderPath: string) {
    this.isLoading = true
    try {
      const course = await window.api.importCourse(folderPath)
      this.courses = [course, ...this.courses.filter((c) => c.id !== course.id)]
      await this.loadRecentCourses()
      this.syncCache()
      return course
    } finally {
      this.isLoading = false
    }
  }

  async openCourse(courseId: string, autoPlayInMpc = false, targetLessonIdParam?: string) {
    this.isLoading = true
    try {
      let course: Course | null = null
      try {
        course = await window.api.getCourse(courseId)
      } catch (err) {
        console.warn('Failed to load course via IPC, checking local cache:', err)
      }

      if (!course) {
        course = this.courses.find((c) => c.id === courseId) || null
      }

      if (course) {
        this.activeCourse = course
        this.view = 'workspace'
        await this.loadRecentCourses()

        let targetLessonId = targetLessonIdParam || course.lastLessonId
        if (!targetLessonId || !findLessonRecursive(course.modules, targetLessonId)) {
          const firstLesson = getFirstLessonRecursive(course.modules)
          targetLessonId = firstLesson?.id
        }

        if (targetLessonId) {
          const shouldLaunchMpc = autoPlayInMpc && this.playerMode === 'mpc'
          await this.selectLesson(targetLessonId, shouldLaunchMpc)
          if (autoPlayInMpc && this.playerMode === 'embedded') {
            this.embeddedPlayRequestCounter += 1
          }
        }
      }
    } finally {
      this.isLoading = false
    }
  }

  async selectLesson(lessonId: string, autoPlayInMpc = false) {
    this.activeLessonId = lessonId
    if (this.activeCourse) {
      this.activeCourse.lastLessonId = lessonId
      const lesson = findLessonRecursive(this.activeCourse.modules, lessonId)
      window.api.setLessonProgress({
        courseId: this.activeCourse.id,
        lessonId,
        positionMs: lesson?.lastPositionMs || 0,
        durationMs: lesson?.durationMs || 0
      }).catch(() => {})
      this.syncActiveCourseSummary()
      await this.loadNote()
    }
    if (autoPlayInMpc) {
      await this.playInMpc(lessonId)
    }
  }

  async playLesson(lessonId: string) {
    if (this.playerMode === 'embedded') {
      await this.selectLesson(lessonId, false)
      this.embeddedPlayRequestCounter += 1
    } else {
      await this.selectLesson(lessonId, true)
    }
  }

  async playInMpc(lessonId?: string) {
    if (lessonId && lessonId !== this.activeLessonId) {
      await this.selectLesson(lessonId, false)
    }
    const lesson = this.activeLesson
    if (!lesson || !this.activeCourse) return
    await window.api.mpcOpenFile({
      filePath: lesson.absolutePath,
      startMs: lesson.lastPositionMs || 0,
      lessonId: lesson.id
    })
  }

  async playNextLesson() {
    const lessons = this.allLessons
    if (!this.activeLessonId) return
    const currentIndex = lessons.findIndex((l) => l.id === this.activeLessonId)
    if (currentIndex === -1 || currentIndex >= lessons.length - 1) return
    const nextLesson = lessons[currentIndex + 1]
    if (nextLesson) {
      await this.markLessonComplete(this.activeLessonId, true)
      await this.playLesson(nextLesson.id)
    }
  }

  private syncActiveCourseSummary() {
    if (!this.activeCourse) return
    const active = this.activeCourse
    const idx = this.courses.findIndex((c) => c.id === active.id)
    if (idx !== -1) {
      this.courses[idx] = {
        ...this.courses[idx],
        completedLessonsCount: active.completedLessonsCount,
        totalLessonsCount: active.totalLessonsCount,
        lastLessonId: active.lastLessonId,
        lastPositionMs: active.lastPositionMs,
        modules: active.modules
      }
    }
    this.syncCache()
    try {
      const heroCached = localStorage.getItem('nada_cached_hero_data')
      if (heroCached) {
        const parsed = JSON.parse(heroCached)
        if (parsed?.course?.id === active.id) {
          parsed.course = {
            ...parsed.course,
            completedLessonsCount: active.completedLessonsCount,
            totalLessonsCount: active.totalLessonsCount,
            lastLessonId: active.lastLessonId,
            lastPositionMs: active.lastPositionMs,
            modules: active.modules
          }
          parsed.lessonId = active.lastLessonId
          parsed.positionMs = active.lastPositionMs
          localStorage.setItem('nada_cached_hero_data', JSON.stringify(parsed))
        }
      }
    } catch {}
  }

  async markLessonComplete(lessonId: string, completed: boolean) {
    if (!this.activeCourse) return

    const all = this.allLessons
    function updateComplete(modules: Module[]): boolean {
      for (const mod of modules) {
        const lesson = mod.lessons.find((l) => l.id === lessonId)
        if (lesson) {
          lesson.isCompleted = completed
          lesson.completedAt = completed ? new Date().toISOString() : undefined
          mod.completedLessonsCount =
            mod.lessons.filter((l) => l.isCompleted).length +
            (mod.subModules || []).reduce((sum, sm) => sum + sm.completedLessonsCount, 0)
          return true
        }
        if (mod.subModules && updateComplete(mod.subModules)) {
          mod.completedLessonsCount =
            mod.lessons.filter((l) => l.isCompleted).length +
            mod.subModules.reduce((sum, sm) => sum + sm.completedLessonsCount, 0)
          return true
        }
      }
      return false
    }

    updateComplete(this.activeCourse.modules)
    this.activeCourse.completedLessonsCount = all.filter((l) => l.isCompleted).length
    this.syncActiveCourseSummary()

    await window.api.toggleLessonComplete({
      courseId: this.activeCourse.id,
      lessonId,
      completed
    })
  }

  async markModuleComplete(moduleOrId: Module | string, completed: boolean) {
    if (!this.activeCourse) return

    const targetMod: Module | null =
      typeof moduleOrId === 'string'
        ? findModuleRecursive(this.activeCourse.modules, moduleOrId)
        : moduleOrId

    if (!targetMod) return

    function collectLessons(m: Module): Lesson[] {
      const list: Lesson[] = m.lessons ? [...m.lessons] : []
      if (m.subModules && m.subModules.length > 0) {
        for (const sm of m.subModules) {
          list.push(...collectLessons(sm))
        }
      }
      return list
    }

    const lessonsToUpdate = collectLessons(targetMod)
    if (lessonsToUpdate.length === 0) return

    const nowIso = new Date().toISOString()

    for (const l of lessonsToUpdate) {
      l.isCompleted = completed
      l.completedAt = completed ? nowIso : undefined
    }

    function recalc(modules: Module[]) {
      for (const m of modules) {
        if (m.subModules && m.subModules.length > 0) {
          recalc(m.subModules)
        }
        const directCompleted = (m.lessons || []).filter((l) => l.isCompleted).length
        const subCompleted = (m.subModules || []).reduce((sum, sm) => sum + sm.completedLessonsCount, 0)
        m.completedLessonsCount = directCompleted + subCompleted
      }
    }

    recalc(this.activeCourse.modules)
    this.activeCourse.completedLessonsCount = this.allLessons.filter((l) => l.isCompleted).length
    this.syncActiveCourseSummary()

    await window.api.toggleLessonsCompleteBatch({
      courseId: this.activeCourse.id,
      lessonIds: lessonsToUpdate.map((l) => l.id),
      completed
    })
  }

  async updateLessonProgress(lessonId: string, positionMs: number, durationMs: number) {
    if (!this.activeCourse) return
    await window.api.setLessonProgress({
      courseId: this.activeCourse.id,
      lessonId,
      positionMs,
      durationMs
    })

    function updatePos(modules: Module[]): boolean {
      for (const mod of modules) {
        const lesson = mod.lessons.find((l) => l.id === lessonId)
        if (lesson) {
          lesson.lastPositionMs = positionMs
          lesson.durationMs = durationMs
          return true
        }
        if (mod.subModules && updatePos(mod.subModules)) {
          return true
        }
      }
      return false
    }

    updatePos(this.activeCourse.modules)
    this.activeCourse.lastLessonId = lessonId
    this.activeCourse.lastPositionMs = positionMs
    this.syncActiveCourseSummary()
  }

  async loadNote() {
    if (!this.activeCourse || !this.activeLessonId) return
    try {
      const note = await window.api.getNote({
        courseId: this.activeCourse.id,
        lessonId: this.activeLessonId
      })
      this.activeNoteContent = note?.markdownContent || ''
    } catch {
      this.activeNoteContent = ''
    }
  }

  async saveNote(content: string) {
    this.activeNoteContent = content
    if (!this.activeCourse || !this.activeLessonId) return

    this.isSavingNote = true
    if (this.noteSaveTimeout) clearTimeout(this.noteSaveTimeout)
    this.noteSaveTimeout = setTimeout(async () => {
      try {
        if (!this.activeCourse || !this.activeLessonId) return
        await window.api.saveNote({
          courseId: this.activeCourse.id,
          lessonId: this.activeLessonId,
          content
        })
        this.lastNoteSavedAt = new Date()
      } finally {
        this.isSavingNote = false
      }
    }, 600)
  }

  async renameCourse(courseId: string, newTitle: string): Promise<boolean> {
    const clean = newTitle.trim()
    if (!clean) return false
    try {
      const ok = await window.api.renameCourse(courseId, clean)
      if (ok) {
        const c = this.courses.find((item) => item.id === courseId)
        if (c) {
          c.title = clean
          c.cleanTitle = clean
        }
        const r = this.recentCourses.find((item) => item.id === courseId)
        if (r) {
          r.title = clean
        }
        if (this.activeCourse?.id === courseId) {
          this.activeCourse.title = clean
          this.activeCourse.cleanTitle = clean
        }
        this.syncCache()

        try {
          const heroCached = localStorage.getItem('nada_cached_hero_data')
          if (heroCached) {
            const parsed = JSON.parse(heroCached)
            if (parsed?.course?.id === courseId) {
              parsed.course.title = clean
              parsed.course.cleanTitle = clean
              localStorage.setItem('nada_cached_hero_data', JSON.stringify(parsed))
            }
          }
        } catch {}

        return true
      }
    } catch (e) {
      console.error('Failed to rename course:', e)
    }
    return false
  }

  async deleteCourse(courseId: string) {
    await window.api.deleteCourse(courseId)
    this.courses = this.courses.filter((c) => c.id !== courseId)
    this.recentCourses = this.recentCourses.filter((c) => c.id !== courseId)
    this.syncCache()
    if (this.activeCourse?.id === courseId) {
      this.goToDashboard()
    }
  }

  goToDashboard() {
    this.syncActiveCourseSummary()
    this.activeCourse = null
    this.activeLessonId = null
    this.activeNoteContent = ''
    this.view = 'dashboard'
    void this.loadCourses()
  }

  async refreshActiveCourse() {
    if (!this.activeCourse) return
    const course = await window.api.rescanCourse(this.activeCourse.id)
    if (course) {
      this.activeCourse = course
    }
  }
}

export const courseStore = new CourseStore()

export function useCourseStore() {
  return courseStore
}

