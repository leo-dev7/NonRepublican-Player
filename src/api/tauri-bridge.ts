import { invoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import { open } from '@tauri-apps/plugin-dialog'
import { openPath as tauriOpenPath } from '@tauri-apps/plugin-opener'

import type {
  LessonProgressPayload,
  LessonTogglePayload,
  LessonsBatchTogglePayload,
  NoteGetPayload,
  NoteSavePayload,
  MpcOpenFilePayload,
  MpcCommandPayload,
  MpcSeekPayload,
  MpcSnapshotPayload,
  MpcSnapshotResult,
  FileReadTextPayload
} from '../shared/types/ipc'
import type { Course, LessonNote, CourseListEntry } from '../shared/types/course'
import type { MpcLiveState } from '../shared/types/mpc'
import type { AppSettings } from '../shared/types/settings'

export const api = {
  // ── Course ──
  importCourse: (folderPath: string): Promise<Course> =>
    invoke('course_import', { folderPath }),
  getAllCourses: (): Promise<Course[]> =>
    invoke('course_get_all'),
  getRecentCourses: (): Promise<CourseListEntry[]> =>
    invoke('course_get_recent'),
  getCourse: (courseId: string): Promise<Course | null> =>
    invoke('course_get', { courseId }),
  deleteCourse: (courseId: string): Promise<void> =>
    invoke('course_delete', { courseId }),
  rescanCourse: (courseId: string): Promise<Course> =>
    invoke('course_rescan', { courseId }),
  renameCourse: (courseId: string, title: string): Promise<boolean> =>
    invoke('course_rename', { courseId, title }),
  getLastCourse: (): Promise<{ course: Course; lessonId?: string; positionMs?: number } | null> =>
    invoke('course_get_last'),

  // ── Lesson ──
  setLessonProgress: (payload: LessonProgressPayload): Promise<void> =>
    invoke('lesson_set_progress', { payload }),
  toggleLessonComplete: (payload: LessonTogglePayload): Promise<void> =>
    invoke('lesson_toggle_complete', { payload }),
  toggleLessonsCompleteBatch: (payload: LessonsBatchTogglePayload): Promise<void> =>
    invoke('lessons_toggle_complete', { payload }),

  // ── Notes ──
  getNote: (payload: NoteGetPayload): Promise<LessonNote> =>
    invoke('note_get', { payload }),
  saveNote: (payload: NoteSavePayload): Promise<void> =>
    invoke('note_save', { payload }),

  // ── MPC ──
  mpcOpenFile: (payload: MpcOpenFilePayload): Promise<void> =>
    invoke('mpc_open_file', { payload }),
  mpcCommand: (payload: MpcCommandPayload): Promise<void> =>
    invoke('mpc_command', { payload }),
  mpcSeek: (payload: MpcSeekPayload): Promise<void> =>
    invoke('mpc_seek', { payload }),
  mpcSnapshot: (payload: MpcSnapshotPayload): Promise<MpcSnapshotResult> =>
    invoke('mpc_snapshot', { payload }),
  mpcSnapshotToClipboard: async (): Promise<{ success: boolean; error?: string }> => {
    try {
      const res = await invoke<{ success?: boolean; error?: string } | null>(
        'mpc_snapshot_to_clipboard'
      )
      if (res && typeof res === 'object' && 'success' in res) {
        return { success: !!res.success, error: res.error }
      }
      return { success: true }
    } catch (e) {
      return { success: false, error: e instanceof Error ? e.message : String(e) }
    }
  },
  mpcDetect: (): Promise<string | null> =>
    invoke('mpc_detect'),
  onMpcStateUpdate: (callback: (state: MpcLiveState) => void): (() => void) => {
    let unlisten: UnlistenFn | null = null
    listen<MpcLiveState>('mpc:state-update', (event) => {
      callback(event.payload)
    }).then((fn) => {
      unlisten = fn
    })
    return () => {
      if (unlisten) unlisten()
    }
  },

  // ── Settings ──
  getSettings: (): Promise<AppSettings> =>
    invoke('settings_get'),
  setSettings: (settings: Partial<AppSettings>): Promise<void> =>
    invoke('settings_set', { settings }),

  // ── Shell & External Apps ──
  openPath: async (filePath: string): Promise<string> => {
    try {
      await invoke('shell_open_path', { filePath })
      return ''
    } catch {
      try {
        await tauriOpenPath(filePath)
      } catch {}
      return ''
    }
  },
  openInExplorer: (filePath: string): Promise<void> =>
    invoke('shell_open_in_explorer', { filePath }),
  openInVSCode: (folderPath: string): Promise<void> =>
    invoke('shell_open_in_vscode', { folderPath }),
  openInObsidian: (folderPath: string): Promise<void> =>
    invoke('shell_open_in_obsidian', { folderPath }),
  snapAssist: (): Promise<void> =>
    invoke('shell_snap_assist'),
  copyToClipboard: (text: string): Promise<void> =>
    invoke('clipboard_copy', { text }),
  saveSnapshotBase64: (payload: {
    courseRootPath: string
    lessonId: string
    positionMs: number
    dataUrl: string
  }): Promise<{ savePath: string; relativePath: string; filename: string; obsidianLink: string }> =>
    invoke('snapshot_save_base64', { payload }),

  // ── File ──
  readTextFile: (payload: FileReadTextPayload): Promise<string> =>
    invoke('file_read_text', { payload }),
  writeTextFile: (payload: { filePath: string; content: string }): Promise<void> =>
    invoke('file_write_text', { payload }),
  selectFolder: async (): Promise<string | null> => {
    const selected = await open({
      directory: true,
      multiple: false
    })
    if (selected === null || Array.isArray(selected)) {
      return (selected as unknown as string[])?.[0] ?? null
    }
    return selected as string
  },

  // ── Watcher ──
  onWatcherChanged: (callback: (courseId: string) => void): (() => void) => {
    let unlisten: UnlistenFn | null = null
    listen<{ courseId: string }>('watcher:changed', (event) => {
      callback(event.payload.courseId)
    }).then((fn) => {
      unlisten = fn
    })
    return () => {
      if (unlisten) unlisten()
    }
  },

  // ── Window Controls ──
  windowMinimize: async (): Promise<void> => {
    try {
      await invoke('window_minimize')
    } catch {
      try {
        const { getCurrentWindow } = await import('@tauri-apps/api/window')
        await getCurrentWindow().minimize()
      } catch {}
    }
  },
  windowMaximize: async (): Promise<void> => {
    try {
      await invoke('window_maximize')
    } catch {
      try {
        const { getCurrentWindow } = await import('@tauri-apps/api/window')
        await getCurrentWindow().toggleMaximize()
      } catch {}
    }
  },
  windowClose: async (minimizeOnClose = true): Promise<void> => {
    try {
      await invoke('window_close', { minimizeOnClose })
    } catch {
      try {
        const { getCurrentWindow } = await import('@tauri-apps/api/window')
        if (minimizeOnClose) {
          await getCurrentWindow().hide().catch(() => getCurrentWindow().minimize())
        } else {
          await getCurrentWindow().close()
        }
      } catch {}
    }
  }
}

// Expose on global window object to match Electron's preload window.api
;(window as unknown as { api: typeof api }).api = api

export type ElectronAPI = typeof api

