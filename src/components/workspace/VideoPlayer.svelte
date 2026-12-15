<script lang="ts">
  import { onMount, onDestroy, tick } from 'svelte'
  import { convertFileSrc } from '@tauri-apps/api/core'
  import { listen, type UnlistenFn } from '@tauri-apps/api/event'
  import {
    Play,
    Pause,
    RotateCcw,
    RotateCw,
    Tv,
    SkipForward,
    LayoutPanelLeft,
    FolderOpen,
    CheckCircle2,
    ExternalLink,
    Maximize,
    Minimize,
    Paperclip,
    FileText,
    FileCode,
    Archive,
    File,
    Clock,
    Copy,
    Trash2,
    Check,
    CheckCheck,
    Volume2,
    VolumeX,
    Download,
    MonitorPlay,
    Camera
  } from 'lucide-svelte'
  import { fade } from 'svelte/transition'
  import type { Course, Lesson, Attachment, Module } from '@shared/types/course'
  import { useTimeFormat } from '../../composables/useTimeFormat'
  import { useCourseStore } from '../../stores/courseStore'
  import { useMpcStore } from '../../stores/mpcStore'
  import { useMpcControls } from '../../composables/useMpcControls'

  interface Props {
    course: Course
    lesson: Lesson | null
    mpcConnected?: boolean
    onPlayNext?: () => void
    onOpenMpc?: () => void
  }

  let { course, lesson, mpcConnected = false, onPlayNext, onOpenMpc }: Props = $props()

  const courseStore = useCourseStore()
  const mpcStore = useMpcStore()
  const mpc = useMpcControls()
  const { msToTime } = useTimeFormat()

  let displayMode = $derived(courseStore.playerMode)
  let isStartingMpc = $state(false)
  let toastMessage = $state<string | null>(null)
  let toastTimeout: ReturnType<typeof setTimeout> | null = null

  let videoRef = $state<HTMLVideoElement | null>(null)
  let containerRef = $state<HTMLDivElement | null>(null)
  let embeddedPlaying = $state(false)
  let embeddedCurrentTime = $state(0)
  let embeddedDuration = $state(0)
  let embeddedVolume = $state(1)
  let embeddedMuted = $state(false)
  let embeddedRate = $state(1)
  let embeddedFullscreen = $state(false)
  let showSpeedMenu = $state(false)
  let hoverSeekTime = $state<number | null>(null)
  let hoverSeekPercent = $state(0)
  const availableSpeeds = [0.75, 1.0, 1.25, 1.5, 1.75, 2.0]
  let notesTextareaRef = $state<HTMLTextAreaElement | null>(null)
  let hasMediaError = $state(false)
  let mediaErrorMessage = $state('')

  // Web Audio API GainNode pipeline for boosting audio above 100% (up to 300%)
  const audioPipelines = new WeakMap<
    HTMLVideoElement,
    { ctx: AudioContext; gain: GainNode }
  >()
  let activeAudioCtx: AudioContext | null = null
  let lastHandledPlayCounter = 0
  let shouldAutoPlayOnLoad = false

  function setDisplayMode(mode: 'mpc' | 'embedded') {
    if (mode === 'mpc' && videoRef && !videoRef.paused) {
      videoRef.pause()
      embeddedPlaying = false
    }
    courseStore.setPlayerMode(mode)
  }

  function ensureAudioBoostPipeline(
    video: HTMLVideoElement
  ): { ctx: AudioContext; gain: GainNode } | null {
    const existing = audioPipelines.get(video)
    if (existing) {
      if (existing.ctx.state === 'suspended') {
        existing.ctx.resume().catch(() => {})
      }
      return existing
    }
    try {
      const AudioCtx =
        window.AudioContext ||
        (window as unknown as { webkitAudioContext: typeof AudioContext }).webkitAudioContext
      if (!AudioCtx) return null
      const ctx = new AudioCtx()
      const source = ctx.createMediaElementSource(video)
      const gain = ctx.createGain()
      source.connect(gain)
      gain.connect(ctx.destination)
      const pipeline = { ctx, gain }
      audioPipelines.set(video, pipeline)
      activeAudioCtx = ctx
      return pipeline
    } catch (e) {
      console.warn('Web Audio boost unavailable:', e)
      return null
    }
  }

  function applyVolumeToVideo(video: HTMLVideoElement, vol: number, muted: boolean) {
    const clamped = Math.max(0, Math.min(3, vol))
    video.muted = muted || clamped === 0
    if (clamped <= 1) {
      video.volume = clamped
      const existing = audioPipelines.get(video)
      if (existing) {
        existing.gain.gain.value = 1
      }
    } else {
      video.volume = 1
      const pipeline = ensureAudioBoostPipeline(video)
      if (pipeline) {
        pipeline.gain.gain.value = clamped
      }
    }
  }

  let volumePercent = $derived(Math.round((embeddedMuted ? 0 : embeddedVolume) * 100))
  let isAudioBoosted = $derived(!embeddedMuted && embeddedVolume > 1.001)

  let isMpcActiveWithThisLesson = $derived.by(() => {
    if (!mpcStore.isConnected || !lesson) return false
    if (mpcStore.state.activeLessonId === lesson.id) return true
    if (mpcStore.state.activeFilePath) {
      const curPath = mpcStore.state.activeFilePath.toLowerCase().replace(/\\/g, '/')
      const lessonPath = lesson.relativePath.toLowerCase().replace(/\\/g, '/')
      return curPath.endsWith(lessonPath)
    }
    return false
  })

  let livePositionMs = $derived.by(() => {
    if (displayMode === 'embedded') {
      return Math.round(embeddedCurrentTime * 1000)
    }
    if (isMpcActiveWithThisLesson) {
      return mpcStore.state.positionMs
    }
    return lesson?.lastPositionMs || 0
  })

  let liveDurationMs = $derived.by(() => {
    if (displayMode === 'embedded') {
      return Math.round(embeddedDuration * 1000)
    }
    if (isMpcActiveWithThisLesson && mpcStore.state.durationMs > 0) {
      return mpcStore.state.durationMs
    }
    return lesson?.durationMs || 0
  })

  let progressPercent = $derived.by(() => {
    if (liveDurationMs <= 0) return 0
    return Math.min(100, (livePositionMs / liveDurationMs) * 100)
  })

  let isCurrentModuleAllCompleted = $derived.by(() => {
    if (!courseStore.activeModule) return false
    const mod = courseStore.activeModule
    function checkAll(m: Module): boolean {
      if (m.lessons && m.lessons.some((l) => !l.isCompleted)) return false
      if (m.subModules && m.subModules.length > 0) {
        for (const sm of m.subModules) {
          if (!checkAll(sm)) return false
        }
      }
      return true
    }
    return checkAll(mod)
  })

  async function handleToggleCurrentModuleComplete() {
    if (!courseStore.activeModule) return
    const target = !isCurrentModuleAllCompleted
    await courseStore.markModuleComplete(courseStore.activeModule, target)
    showToast(
      target
        ? `✓ Todas as aulas de "${courseStore.activeModule.cleanTitle}" foram marcadas como concluídas!`
        : `Aulas de "${courseStore.activeModule.cleanTitle}" desmarcadas.`
    )
  }

  let activeModuleAttachments = $derived.by((): Attachment[] => {
    if (!course || !lesson) return []
    function findMod(modules: Module[]): Module | null {
      for (const m of modules) {
        if (m.id === lesson?.moduleId) return m
        if (m.subModules && m.subModules.length > 0) {
          const found = findMod(m.subModules)
          if (found) return found
        }
      }
      return null
    }
    const mod = findMod(course.modules)
    return mod?.attachments || []
  })

  let allCurrentMaterials = $derived.by(() => {
    const list: { att: Attachment; source: 'lesson' | 'module' | 'course' }[] = []
    if (lesson?.attachments) {
      for (const a of lesson.attachments) {
        list.push({ att: a, source: 'lesson' })
      }
    }
    for (const a of activeModuleAttachments) {
      list.push({ att: a, source: 'module' })
    }
    if (course?.attachments) {
      for (const a of course.attachments) {
        list.push({ att: a, source: 'course' })
      }
    }
    return list
  })

  function formatFileSize(bytes: number): string {
    if (!bytes || bytes <= 0) return ''
    if (bytes < 1024) return `${bytes} B`
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`
    return `${(bytes / (1024 * 1024)).toFixed(1)} MB`
  }

  function getMaterialIcon(kind: string) {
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

  async function handleOpenMaterial(path: string) {
    await window.api.openPath(path)
    showToast('Abrindo arquivo...')
  }

  function handleShowInExplorer(path: string) {
    window.api.openInExplorer(path)
  }

  function showToast(msg: string) {
    toastMessage = msg
    if (toastTimeout) clearTimeout(toastTimeout)
    toastTimeout = setTimeout(() => {
      toastMessage = null
    }, 2500)
  }

  async function handleLaunchMpc(withSnap = false) {
    if (!lesson) return
    isStartingMpc = true
    try {
      await courseStore.playInMpc(lesson.id)
      if (withSnap) {
        setTimeout(() => {
          window.api.snapAssist()
        }, 300)
      }
      showToast('Aula iniciada no MPC!')
    } catch {
      showToast('Erro ao abrir MPC. Verifique se está instalado.')
    } finally {
      isStartingMpc = false
    }
  }

  async function handleMpcPlayPause() {
    if (isMpcActiveWithThisLesson) {
      await mpc.playPause()
    } else {
      await handleLaunchMpc()
    }
  }

  async function handleMpcSeek(e: MouseEvent) {
    const bar = e.currentTarget as HTMLElement
    const rect = bar.getBoundingClientRect()
    const ratio = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width))
    const targetMs = Math.round(ratio * (liveDurationMs || 1))

    if (displayMode === 'embedded' && videoRef) {
      videoRef.currentTime = targetMs / 1000
    } else if (mpcStore.isConnected) {
      await mpc.seek(targetMs)
    } else {
      if (lesson) {
        await window.api.mpcOpenFile({
          filePath: lesson.absolutePath,
          startMs: targetMs,
          lessonId: lesson.id
        })
      }
    }
  }

  async function handleMpcRelativeSeek(seconds: number) {
    if (displayMode === 'embedded' && videoRef) {
      videoRef.currentTime = Math.max(0, Math.min(embeddedDuration, videoRef.currentTime + seconds))
    } else if (mpcStore.isConnected) {
      const targetMs = Math.max(0, livePositionMs + seconds * 1000)
      await mpc.seek(targetMs)
    }
  }

  async function setMpcSpeed(speed: number) {
    if (displayMode === 'embedded' && videoRef) {
      embeddedRate = speed
      videoRef.playbackRate = speed
      return
    }
    if (!mpcStore.isConnected) return
    await mpc.speedNormal()
    const diff = Math.round((speed - 1.0) * 10)
    for (let i = 0; i < Math.abs(diff); i++) {
      if (diff > 0) await mpc.speedUp()
      else await mpc.speedDown()
    }
  }

  function handleOpenExplorer() {
    if (lesson) {
      window.api.openInExplorer(lesson.absolutePath)
    }
  }

  let videoSrc = $derived.by(() => {
    if (!lesson?.absolutePath) return ''
    return convertFileSrc(lesson.absolutePath)
  })

  function handleVideoError(e: Event) {
    hasMediaError = true
    const video = e.target as HTMLVideoElement
    const err = video.error
    if (err && err.code === MediaError.MEDIA_ERR_SRC_NOT_SUPPORTED) {
      mediaErrorMessage = 'Este formato (MKV/HEVC/AC3) requer o MPC com aceleração de hardware nativa.'
    } else {
      mediaErrorMessage = 'Erro de codec no player embutido. Recomendado usar o MPC.'
    }
  }

  function toggleEmbeddedPlay() {
    if (!videoRef) return
    if (videoRef.paused) {
      if (embeddedVolume > 1) {
        ensureAudioBoostPipeline(videoRef)
      }
      applyVolumeToVideo(videoRef, embeddedVolume, embeddedMuted)
      videoRef
        .play()
        .then(() => {
          embeddedPlaying = true
        })
        .catch(() => {})
    } else {
      videoRef.pause()
      embeddedPlaying = false
    }
  }

  let lastShotTime = 0
  async function captureEmbeddedScreenshot() {
    const now = Date.now()
    if (now - lastShotTime < 350) return
    lastShotTime = now

    if (!videoRef || videoRef.videoWidth === 0 || videoRef.videoHeight === 0) {
      showToast('Reproduza o vídeo antes de capturar o frame.')
      return
    }
    try {
      const canvas = document.createElement('canvas')
      canvas.width = videoRef.videoWidth
      canvas.height = videoRef.videoHeight
      const ctx = canvas.getContext('2d')
      if (!ctx) return
      ctx.drawImage(videoRef, 0, 0, canvas.width, canvas.height)
      const blob = await new Promise<Blob | null>((resolve) =>
        canvas.toBlob((b) => resolve(b), 'image/png')
      )
      if (!blob) throw new Error('Falha ao gerar imagem')
      await navigator.clipboard.write([new ClipboardItem({ 'image/png': blob })])
      showToast('Print do frame copiado para a área de transferência!')
    } catch {
      showToast('Não foi possível copiar o print do frame.')
    }
  }

  let lastProgressSaveTime = 0
  function handleEmbeddedTimeUpdate() {
    if (!videoRef || !lesson) return
    embeddedCurrentTime = videoRef.currentTime
    embeddedDuration = videoRef.duration || 0

    const now = Date.now()
    if (now - lastProgressSaveTime > 3000) {
      lastProgressSaveTime = now
      const curMs = Math.round(videoRef.currentTime * 1000)
      const durMs = Math.round((videoRef.duration || 0) * 1000)
      courseStore.updateLessonProgress(lesson.id, curMs, durMs)
    }
  }

  function handleEmbeddedPause() {
    if (!videoRef || !lesson) return
    const curMs = Math.round(videoRef.currentTime * 1000)
    const durMs = Math.round((videoRef.duration || 0) * 1000)
    courseStore.updateLessonProgress(lesson.id, curMs, durMs)
  }

  function handleEmbeddedLoadedMetadata() {
    if (!videoRef) return
    hasMediaError = false
    embeddedDuration = videoRef.duration || 0
    videoRef.playbackRate = embeddedRate
    applyVolumeToVideo(videoRef, embeddedVolume, embeddedMuted)
    if (lesson?.lastPositionMs) {
      videoRef.currentTime = lesson.lastPositionMs / 1000
    }
    if (shouldAutoPlayOnLoad) {
      shouldAutoPlayOnLoad = false
      videoRef
        .play()
        .then(() => {
          embeddedPlaying = true
        })
        .catch(() => {})
    }
  }

  function handleEmbeddedSeek(e: MouseEvent) {
    if (!videoRef) return
    const bar = e.currentTarget as HTMLElement
    const rect = bar.getBoundingClientRect()
    const ratio = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width))
    const dur = videoRef.duration || embeddedDuration || 0
    const targetSec = ratio * dur
    videoRef.currentTime = targetSec
    embeddedCurrentTime = targetSec
  }

  function handleSeekHover(e: MouseEvent) {
    const bar = e.currentTarget as HTMLElement
    const rect = bar.getBoundingClientRect()
    const ratio = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width))
    hoverSeekPercent = ratio * 100
    const dur = videoRef?.duration || embeddedDuration || 0
    hoverSeekTime = ratio * dur
  }

  function seekRelative(seconds: number) {
    if (!videoRef) return
    const dur = videoRef.duration || embeddedDuration || 0
    const targetSec = Math.max(0, Math.min(dur, videoRef.currentTime + seconds))
    videoRef.currentTime = targetSec
    embeddedCurrentTime = targetSec
  }

  function setEmbeddedSpeed(rate: number) {
    embeddedRate = rate
    if (videoRef) {
      videoRef.playbackRate = rate
    }
    showSpeedMenu = false
    localStorage.setItem('embedded_playback_rate', String(rate))
    showToast(`Velocidade: ${rate}x`)
  }

  function setVolume(val: number) {
    const clamped = Math.max(0, Math.min(3, Math.round(val * 100) / 100))
    embeddedVolume = clamped
    if (clamped === 0) {
      embeddedMuted = true
    } else if (embeddedMuted) {
      embeddedMuted = false
    }
    if (videoRef) {
      applyVolumeToVideo(videoRef, clamped, embeddedMuted)
    }
    try {
      localStorage.setItem('embedded_volume', String(clamped))
    } catch {}
  }

  function resetVolumeTo100() {
    setVolume(1)
    showToast('Volume restaurado para 100%')
  }

  function toggleMute() {
    if (!videoRef) return
    embeddedMuted = !embeddedMuted
    applyVolumeToVideo(videoRef, embeddedVolume, embeddedMuted)
  }

  function handleNoteInput(e: Event) {
    const text = (e.target as HTMLTextAreaElement).value
    courseStore.saveNote(text)
  }

  async function insertCurrentTimestamp() {
    const timeStr = `[${msToTime(embeddedCurrentTime * 1000)}] `
    const cur = courseStore.activeNoteContent
    const textarea = notesTextareaRef

    if (textarea) {
      const start = textarea.selectionStart
      const end = textarea.selectionEnd
      const before = cur.substring(0, start)
      const after = cur.substring(end)
      const prefix = (start > 0 && cur[start - 1] !== '\n' && cur[start - 1] !== ' ') ? ' ' : ''
      const newText = before + prefix + timeStr + after
      courseStore.saveNote(newText)
      await tick()
      textarea.focus()
      const newPos = start + prefix.length + timeStr.length
      textarea.setSelectionRange(newPos, newPos)
    } else {
      courseStore.saveNote(cur ? `${cur}\n${timeStr}` : timeStr)
    }
    showToast('✓ Minutagem inserida na anotação')
  }

  function handleCopyNote() {
    if (!courseStore.activeNoteContent) return
    window.api.copyToClipboard(courseStore.activeNoteContent)
    showToast('✓ Anotações copiadas!')
  }

  async function handleExportNote() {
    if (!courseStore.activeNoteContent) return
    const rawTitle = lesson?.cleanTitle || 'anotacoes'
    const safeTitle = rawTitle.replace(/[\\/:*?"<>|]/g, '_')
    const defaultFilename = `${safeTitle}.md`

    try {
      const { save } = await import('@tauri-apps/plugin-dialog')
      const targetPath = await save({
        title: 'Exportar Anotações (.md)',
        defaultPath: defaultFilename,
        filters: [{ name: 'Markdown (*.md)', extensions: ['md'] }]
      })

      if (targetPath) {
        await window.api.writeTextFile({
          filePath: targetPath,
          content: courseStore.activeNoteContent
        })
        showToast('✓ Anotações exportadas com sucesso!')
        return
      }
    } catch {
      // Fallback: browser download
      try {
        const blob = new Blob([courseStore.activeNoteContent], { type: 'text/markdown;charset=utf-8' })
        const url = URL.createObjectURL(blob)
        const a = document.createElement('a')
        a.href = url
        a.download = defaultFilename
        document.body.appendChild(a)
        a.click()
        document.body.removeChild(a)
        URL.revokeObjectURL(url)
        showToast('✓ Anotações exportadas com sucesso!')
      } catch {
        showToast('Erro ao exportar anotações')
      }
    }
  }

  function handleClearNote() {
    if (confirm('Deseja limpar as anotações desta aula?')) {
      courseStore.saveNote('')
      showToast('Anotações limpas')
    }
  }

  let parsedTimestamps = $derived.by(() => {
    const content = courseStore.activeNoteContent
    if (!content) return []
    const matches = content.matchAll(/(?:\[)?(\d{1,2}:(?:\d{2}:)?\d{2})(?:\])?/g)
    const result: { raw: string; seconds: number }[] = []
    const seen = new Set<string>()

    for (const m of matches) {
      const raw = m[1]
      if (seen.has(raw)) continue
      seen.add(raw)
      const parts = raw.split(':').map((p) => parseInt(p, 10))
      let seconds = 0
      if (parts.length === 3) {
        seconds = parts[0] * 3600 + parts[1] * 60 + parts[2]
      } else if (parts.length === 2) {
        seconds = parts[0] * 60 + parts[1]
      }
      result.push({ raw, seconds })
    }
    return result
  })

  function jumpToTimestamp(seconds: number) {
    if (!videoRef) return
    videoRef.currentTime = seconds
    embeddedCurrentTime = seconds
    showToast(`Vídeo pulado para ${msToTime(seconds * 1000)}`)
  }

  function toggleFullscreen() {
    if (!containerRef) return
    if (!document.fullscreenElement) {
      containerRef.requestFullscreen().then(() => {
        embeddedFullscreen = true
      }).catch(() => {})
    } else {
      document.exitFullscreen().then(() => {
        embeddedFullscreen = false
      }).catch(() => {})
    }
  }

  onMount(() => {
    const savedRate = Number(localStorage.getItem('embedded_playback_rate'))
    if (savedRate && !isNaN(savedRate) && savedRate > 0) {
      embeddedRate = savedRate
    }
    const savedVol = Number(localStorage.getItem('embedded_volume'))
    if (!isNaN(savedVol) && localStorage.getItem('embedded_volume') !== null) {
      embeddedVolume = Math.max(0, Math.min(3, savedVol))
    }

    const onFsChange = () => {
      embeddedFullscreen = !!document.fullscreenElement
    }
    document.addEventListener('fullscreenchange', onFsChange)

    let unlistenWebShot: UnlistenFn | null = null
    listen('shortcut:snapshot-trigger', () => {
      if (displayMode === 'embedded') {
        captureEmbeddedScreenshot()
      }
    }).then((fn) => {
      unlistenWebShot = fn
    })

    const onKeyDown = (e: KeyboardEvent) => {
      if (displayMode !== 'embedded') return

      // Quick screenshot shortcuts work even when typing inside the Notes textarea
      if (e.code === 'F9' || (e.altKey && e.code === 'KeyS')) {
        e.preventDefault()
        captureEmbeddedScreenshot()
        return
      }

      if (document.activeElement?.tagName === 'TEXTAREA' || document.activeElement?.tagName === 'INPUT') {
        return
      }
      if (!videoRef) return

      if (e.code === 'Space') {
        e.preventDefault()
        toggleEmbeddedPlay()
      } else if (e.code === 'ArrowLeft') {
        e.preventDefault()
        seekRelative(-5)
      } else if (e.code === 'ArrowRight') {
        e.preventDefault()
        seekRelative(5)
      } else if (e.code === 'ArrowUp') {
        e.preventDefault()
        const next = Math.min(3, Math.round((embeddedVolume + 0.1) * 100) / 100)
        setVolume(next)
        showToast(next > 1 ? `Volume: ${Math.round(next * 100)}% (Boost)` : `Volume: ${Math.round(next * 100)}%`)
      } else if (e.code === 'ArrowDown') {
        e.preventDefault()
        const next = Math.max(0, Math.round((embeddedVolume - 0.1) * 100) / 100)
        setVolume(next)
        showToast(next > 1 ? `Volume: ${Math.round(next * 100)}% (Boost)` : `Volume: ${Math.round(next * 100)}%`)
      } else if (e.code === 'KeyM') {
        e.preventDefault()
        toggleMute()
      } else if (e.code === 'KeyF') {
        e.preventDefault()
        toggleFullscreen()
      }
    }
    window.addEventListener('keydown', onKeyDown)

    return () => {
      if (unlistenWebShot) unlistenWebShot()
      document.removeEventListener('fullscreenchange', onFsChange)
      window.removeEventListener('keydown', onKeyDown)
    }
  })

  $effect(() => {
    // Respect user's Web Player selection when a lesson play is requested
    const req = courseStore.embeddedPlayRequestCounter
    if (req > 0 && req !== lastHandledPlayCounter) {
      lastHandledPlayCounter = req
      if (displayMode === 'embedded') {
        shouldAutoPlayOnLoad = true
        if (videoRef && videoRef.readyState >= 2) {
          applyVolumeToVideo(videoRef, embeddedVolume, embeddedMuted)
          videoRef
            .play()
            .then(() => {
              embeddedPlaying = true
              shouldAutoPlayOnLoad = false
            })
            .catch(() => {})
        }
      }
    }
  })

  $effect(() => {
    // When lesson changes, reset media errors, set rate and load notes
    if (lesson?.id) {
      hasMediaError = false
      mediaErrorMessage = ''
      embeddedPlaying = false
      if (videoRef) {
        videoRef.playbackRate = embeddedRate
        applyVolumeToVideo(videoRef, embeddedVolume, embeddedMuted)
      }
      courseStore.loadNote()
    }
  })

  onDestroy(() => {
    if (toastTimeout) clearTimeout(toastTimeout)
    if (activeAudioCtx && activeAudioCtx.state !== 'closed') {
      activeAudioCtx.close().catch(() => {})
    }
  })
</script>

<div class="relative w-full h-full bg-zinc-950 flex flex-col overflow-hidden select-none">
  <!-- Header / Subtitle Info Bar -->
  <div class="px-6 py-3 border-b border-zinc-800/80 bg-zinc-900/60 flex items-center justify-between shrink-0">
    <div class="min-w-0 pr-4">
      <div class="flex items-center gap-2 text-xs text-indigo-400 font-medium truncate">
        <span>{course.cleanTitle}</span>
        <span class="text-zinc-600">•</span>
        <span class="text-zinc-400 truncate">{lesson?.cleanTitle || 'Nenhuma aula selecionada'}</span>
      </div>
    </div>

    <!-- Mode & Status Badges -->
    <div class="flex items-center gap-2.5 shrink-0">
      <!-- Marcar Módulo como Concluído Pill Button -->
      {#if courseStore.activeModule}
        <button
          class="flex items-center gap-1.5 px-2.5 py-1 rounded-full text-xs font-medium border transition-all select-none shadow-sm {
            isCurrentModuleAllCompleted
              ? 'bg-emerald-500/15 border-emerald-500/40 text-emerald-400 hover:bg-emerald-500/25'
              : 'bg-zinc-800/80 border-zinc-700/60 text-zinc-400 hover:text-emerald-300 hover:border-emerald-500/40'
          }"
          title={isCurrentModuleAllCompleted
            ? `Desmarcar todas as aulas do módulo '${courseStore.activeModule.cleanTitle}'`
            : `Marcar todas as aulas do módulo '${courseStore.activeModule.cleanTitle}' como concluídas`}
          onclick={handleToggleCurrentModuleComplete}
        >
          <CheckCheck class="w-3.5 h-3.5" />
          <span>{isCurrentModuleAllCompleted ? 'Módulo Concluído' : 'Concluir Módulo'}</span>
        </button>
      {/if}

      <!-- MPC Live State Pill -->
      <div
        class="flex items-center gap-1.5 px-2.5 py-1 rounded-full text-xs font-medium border {
          isMpcActiveWithThisLesson
            ? (mpcStore.isPlaying ? 'bg-emerald-500/10 border-emerald-500/30 text-emerald-400' : 'bg-amber-500/10 border-amber-500/30 text-amber-400')
            : 'bg-zinc-800/80 border-zinc-700/60 text-zinc-400'
        }"
      >
        <span
          class="w-2 h-2 rounded-full {
            isMpcActiveWithThisLesson
              ? (mpcStore.isPlaying ? 'bg-emerald-400 animate-pulse' : 'bg-amber-400')
              : (mpcStore.isConnected ? 'bg-indigo-400' : 'bg-zinc-600')
          }"
        ></span>
        <span>
          {
            isMpcActiveWithThisLesson
              ? (mpcStore.isPlaying ? 'MPC: Em Reprodução' : 'MPC: Pausado')
              : (mpcStore.isConnected ? 'MPC Conectado' : 'MPC Aguardando')
          }
        </span>
      </div>

      <!-- Segmented Mode Toggle (Centro MPC vs Player Web) -->
      <div class="flex items-center p-0.5 rounded-xl bg-zinc-950/80 border border-zinc-800/90 shadow-inner">
        <button
          class="flex items-center gap-1.5 text-[11px] px-2.5 py-1 rounded-lg font-medium transition-all {
            displayMode === 'mpc'
              ? 'bg-indigo-600 text-white shadow-sm'
              : 'text-zinc-400 hover:text-zinc-200'
          }"
          title="Usar MPC-HC externo como player padrão ao clicar nas aulas"
          onclick={() => setDisplayMode('mpc')}
        >
          <Tv class="w-3 h-3" />
          <span>MPC</span>
        </button>
        <button
          class="flex items-center gap-1.5 text-[11px] px-2.5 py-1 rounded-lg font-medium transition-all {
            displayMode === 'embedded'
              ? 'bg-indigo-600 text-white shadow-sm'
              : 'text-zinc-400 hover:text-zinc-200'
          }"
          title="Usar Player Web embutido como player padrão ao clicar nas aulas"
          onclick={() => setDisplayMode('embedded')}
        >
          <MonitorPlay class="w-3 h-3" />
          <span>Player Web</span>
        </button>
      </div>
    </div>
  </div>

  <!-- MAIN STAGE: MPC Control Companion (Recommended) -->
  {#if displayMode === 'mpc'}
    <div class="flex-1 flex flex-col items-center justify-center p-8 overflow-y-auto">
      <div class="w-full max-w-2xl bg-gradient-to-b from-zinc-900/90 to-zinc-900/50 border border-zinc-800 rounded-2xl p-8 shadow-2xl flex flex-col items-center text-center relative overflow-hidden">
        <!-- Background Glow -->
        <div class="absolute -top-24 -left-24 w-72 h-72 bg-indigo-600/10 rounded-full blur-3xl pointer-events-none"></div>
        <div class="absolute -bottom-24 -right-24 w-72 h-72 bg-emerald-600/10 rounded-full blur-3xl pointer-events-none"></div>

        <!-- Top icon -->
        <div class="p-4 rounded-2xl bg-indigo-500/10 border border-indigo-500/20 text-indigo-400 mb-4 shadow-inner">
          <Tv class="w-10 h-10" />
        </div>

        <!-- Lesson Title -->
        <h2 class="text-xl font-bold text-zinc-100 mb-1 max-w-lg leading-snug">
          {lesson?.cleanTitle || 'Selecione uma aula'}
        </h2>
        <p class="text-xs text-zinc-400 mb-6 font-mono truncate max-w-md">
          {lesson?.originalFilename}
        </p>

        <!-- Big Launch in MPC Buttons -->
        <div class="flex flex-wrap items-center justify-center gap-3 mb-8">
          <button
            class="inline-flex items-center gap-2.5 px-6 py-3 bg-indigo-600 hover:bg-indigo-500 active:scale-95 text-white text-sm font-semibold rounded-xl shadow-lg shadow-indigo-600/30 transition-all"
            onclick={() => handleLaunchMpc(false)}
          >
            <Play class="w-4 h-4 fill-current" />
            <span>{isMpcActiveWithThisLesson ? 'Trazer MPC para Frente' : 'Abrir no MPC-HC'}</span>
          </button>

          <button
            class="inline-flex items-center gap-2 px-5 py-3 bg-zinc-800 hover:bg-zinc-700 active:scale-95 text-zinc-200 hover:text-white text-sm font-medium rounded-xl border border-zinc-700/80 transition-all shadow-sm"
            title="Abre o MPC e divide a tela perfeitamente lado a lado"
            onclick={() => handleLaunchMpc(true)}
          >
            <LayoutPanelLeft class="w-4 h-4 text-indigo-400" />
            <span>Encaixar Lado a Lado</span>
          </button>
        </div>

        <!-- Live MPC Control Console -->
        <div class="w-full bg-zinc-950/70 border border-zinc-800/80 rounded-xl p-5 shadow-inner">
          <!-- Time & Position -->
          <div class="flex items-center justify-between text-xs text-zinc-400 mb-2 font-mono">
            <span class="text-zinc-200 font-semibold">{msToTime(livePositionMs)}</span>
            <span>{msToTime(liveDurationMs)}</span>
          </div>

          <!-- Scrub Seek Bar -->
          <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
          <div
            class="w-full h-2.5 bg-zinc-800 hover:h-3 rounded-full cursor-pointer relative group transition-all duration-150 overflow-hidden mb-5"
            title="Clique para ir a este ponto no MPC"
            onclick={handleMpcSeek}
          >
            <div
              class="h-full bg-gradient-to-r from-indigo-500 to-emerald-500 rounded-full transition-all duration-150"
              style="width: {progressPercent}%"
            ></div>
          </div>

          <!-- Media Remote Controls -->
          <div class="flex flex-wrap items-center justify-between gap-4">
            <!-- Left: Seek jumps -->
            <div class="flex items-center gap-2">
              <button
                class="p-2 rounded-lg text-zinc-400 hover:text-white hover:bg-zinc-800 transition-colors"
                title="Voltar 10s"
                onclick={() => handleMpcRelativeSeek(-10)}
              >
                <RotateCcw class="w-4 h-4" />
              </button>

              <button
                class="p-3 rounded-full bg-indigo-600 hover:bg-indigo-500 active:scale-95 text-white transition-all shadow-md"
                title={isMpcActiveWithThisLesson && mpcStore.isPlaying ? 'Pausar MPC' : 'Reproduzir MPC'}
                onclick={handleMpcPlayPause}
              >
                {#if isMpcActiveWithThisLesson && mpcStore.isPlaying}
                  <Pause class="w-5 h-5 fill-current" />
                {:else}
                  <Play class="w-5 h-5 fill-current" />
                {/if}
              </button>

              <button
                class="p-2 rounded-lg text-zinc-400 hover:text-white hover:bg-zinc-800 transition-colors"
                title="Avançar 10s"
                onclick={() => handleMpcRelativeSeek(10)}
              >
                <RotateCw class="w-4 h-4" />
              </button>
            </div>

            <!-- Center: Speed presets -->
            <div class="flex items-center gap-1 bg-zinc-900/90 p-1 rounded-lg border border-zinc-800">
              {#each [1, 1.25, 1.5, 2] as s (s)}
                <button
                  class="px-2.5 py-1 text-xs font-mono rounded transition-colors {
                    Math.abs((mpcStore.state.playbackRate || 1) - s) < 0.05
                      ? 'bg-indigo-600 text-white font-semibold'
                      : 'text-zinc-400 hover:text-zinc-200'
                  }"
                  onclick={() => setMpcSpeed(s)}
                >
                  {s}x
                </button>
              {/each}
            </div>

            <!-- Right: Next Lesson -->
            <div class="flex items-center gap-2">
              <button
                class="flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-xs font-medium bg-zinc-800 hover:bg-zinc-700 text-zinc-200 hover:text-white transition-colors"
                title="Próxima aula do módulo"
                onclick={() => courseStore.playNextLesson()}
              >
                <span>Próxima</span>
                <SkipForward class="w-3.5 h-3.5 text-emerald-400" />
              </button>
            </div>
          </div>
        </div>

        <!-- Quick Actions Footer -->
        <div class="w-full flex items-center justify-between mt-5 pt-4 border-t border-zinc-800/80 text-xs text-zinc-400">
          <button
            class="flex items-center gap-1.5 hover:text-zinc-200 transition-colors"
            onclick={handleOpenExplorer}
          >
            <FolderOpen class="w-3.5 h-3.5 text-amber-400" />
            <span>Mostrar arquivo no Explorer</span>
          </button>

          <div class="flex items-center gap-4">
            <!-- Marcar Módulo como Concluído -->
            {#if courseStore.activeModule}
              <button
                class="flex items-center gap-1.5 transition-colors {isCurrentModuleAllCompleted ? 'text-emerald-400 font-semibold' : 'hover:text-emerald-300 text-zinc-400'}"
                title={isCurrentModuleAllCompleted
                  ? `Desmarcar todas as aulas de '${courseStore.activeModule.cleanTitle}'`
                  : `Marcar todas as aulas de '${courseStore.activeModule.cleanTitle}' como concluídas`}
                onclick={handleToggleCurrentModuleComplete}
              >
                <CheckCheck class="w-4 h-4" />
                <span>{isCurrentModuleAllCompleted ? 'Módulo Concluído' : 'Marcar Módulo como Concluído'}</span>
              </button>
            {/if}

            <!-- Marcar Aula como Concluída -->
            {#if lesson}
              <button
                class="flex items-center gap-1.5 transition-colors {lesson.isCompleted ? 'text-emerald-400 font-semibold' : 'hover:text-zinc-200'}"
                onclick={() => courseStore.markLessonComplete(lesson!.id, !lesson!.isCompleted)}
              >
                <CheckCircle2 class="w-4 h-4" />
                <span>{lesson.isCompleted ? 'Aula Concluída' : 'Marcar como Concluída'}</span>
              </button>
            {/if}
          </div>
        </div>

        <!-- Materials & Attachments (Lesson, Subfolders & Module) -->
        {#if allCurrentMaterials.length > 0}
          <div class="w-full mt-6 bg-zinc-950/70 border border-zinc-800 rounded-xl p-4 text-left">
            <div class="flex items-center justify-between mb-3">
              <div class="flex items-center gap-2">
                <Paperclip class="w-4 h-4 text-indigo-400" />
                <h4 class="text-xs font-semibold text-zinc-200 uppercase tracking-wider">
                  Materiais de Apoio da Aula & Módulo
                </h4>
                <span class="px-1.5 py-0.2 bg-zinc-800 text-[10px] rounded-full text-indigo-400 font-mono">
                  {allCurrentMaterials.length}
                </span>
              </div>
            </div>

            <div class="grid grid-cols-1 sm:grid-cols-2 gap-2 max-h-56 overflow-y-auto">
              {#each allCurrentMaterials as item (item.att.id)}
                {@const Icon = getMaterialIcon(item.att.kind)}
                <div
                  class="flex items-center justify-between gap-2 p-2 rounded-lg bg-zinc-900/90 hover:bg-zinc-800/80 border border-zinc-800/80 group transition-all"
                >
                  <div class="flex items-center gap-2 min-w-0 flex-1">
                    <Icon
                      class="w-4 h-4 shrink-0 {
                        item.att.kind === 'pdf' ? 'text-rose-400' :
                        item.att.kind === 'code' ? 'text-sky-400' :
                        item.att.kind === 'archive' ? 'text-amber-400' :
                        item.att.kind === 'text' ? 'text-emerald-400' :
                        'text-zinc-400'
                      }"
                    />
                    <div class="min-w-0 flex-1">
                      <div class="text-xs font-medium text-zinc-200 group-hover:text-white truncate" title={item.att.filename}>
                        {item.att.cleanTitle}
                      </div>
                      <div class="text-[10px] text-zinc-500 font-mono flex items-center gap-1">
                        <span class="px-1 py-0.2 rounded bg-zinc-800 text-[9px] uppercase text-zinc-400">
                          {item.source === 'lesson' ? 'Aula' : (item.source === 'module' ? 'Módulo' : 'Geral')}
                        </span>
                        {#if item.att.sizeBytes}
                          <span>• {formatFileSize(item.att.sizeBytes)}</span>
                        {/if}
                      </div>
                    </div>
                  </div>

                  <div class="flex items-center gap-1 shrink-0">
                    <button
                      class="p-1 rounded text-zinc-400 hover:text-white hover:bg-zinc-700/60"
                      title="Mostrar arquivo no Explorer"
                      onclick={() => handleShowInExplorer(item.att.absolutePath)}
                    >
                      <FolderOpen class="w-3.5 h-3.5" />
                    </button>
                    <button
                      class="p-1 rounded text-zinc-400 hover:text-indigo-300 hover:bg-zinc-700/60"
                      title="Abrir arquivo no aplicativo padrão"
                      onclick={() => handleOpenMaterial(item.att.absolutePath)}
                    >
                      <ExternalLink class="w-3.5 h-3.5" />
                    </button>
                  </div>
                </div>
              {/each}
            </div>
          </div>
        {/if}
      </div>
    </div>
  {:else}
    <!-- OPTIONAL EMBEDDED WEB PLAYER STAGE (With Video Player + Notes underneath) -->
    <div class="flex-1 flex flex-col overflow-y-auto bg-zinc-950">
      <!-- Video Screen Container -->
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div
        bind:this={containerRef}
        class="relative bg-black w-full shrink-0 flex flex-col justify-center items-center overflow-hidden group select-none transition-all duration-200 {
          embeddedFullscreen ? 'h-screen w-screen' : 'h-[50vh] min-h-[340px] max-h-[580px] border-b border-zinc-800'
        }"
      >
        <!-- svelte-ignore a11y_media_has_caption -->
        <video
          bind:this={videoRef}
          src={videoSrc}
          crossorigin="anonymous"
          class="w-full h-full object-contain cursor-pointer"
          playsinline
          onclick={toggleEmbeddedPlay}
          ondblclick={toggleFullscreen}
          onplay={() => (embeddedPlaying = true)}
          ontimeupdate={handleEmbeddedTimeUpdate}
          onpause={() => {
            embeddedPlaying = false
            handleEmbeddedPause()
          }}
          onended={() => {
            embeddedPlaying = false
            handleEmbeddedPause()
          }}
          onloadedmetadata={handleEmbeddedLoadedMetadata}
          onerror={handleVideoError}
        ></video>

        <!-- Codec Error Alert in Embedded Mode -->
        {#if hasMediaError}
          <div
            class="absolute inset-0 bg-zinc-950/95 flex flex-col items-center justify-center p-8 text-center z-30"
          >
            <div class="p-4 rounded-2xl bg-indigo-500/10 border border-indigo-500/30 mb-4">
              <Tv class="w-12 h-12 text-indigo-400" />
            </div>
            <h3 class="text-lg font-bold text-zinc-100 mb-2">Este formato de vídeo requer o MPC</h3>
            <p class="text-xs text-zinc-400 max-w-md mb-6 leading-relaxed">
              {mediaErrorMessage}
            </p>
            <button
              class="px-6 py-3 bg-indigo-600 hover:bg-indigo-500 text-white text-sm font-semibold rounded-xl flex items-center gap-2.5 shadow-xl hover:scale-105 active:scale-95 transition-all"
              onclick={() => {
                setDisplayMode('mpc')
                handleLaunchMpc()
              }}
            >
              <Play class="w-4 h-4 fill-current" />
              <span>Voltar para o Modo MPC</span>
            </button>
          </div>
        {/if}

        <!-- Embedded Controls Bar -->
        {#if !hasMediaError}
          <div
            class="absolute bottom-0 left-0 right-0 p-4 bg-gradient-to-t from-black/95 via-black/80 to-transparent flex flex-col gap-2 z-20"
          >
            <!-- Seek Bar with Hover Preview & Scrubbing -->
            <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
            <div
              class="py-2 cursor-pointer group/bar relative"
              onclick={handleEmbeddedSeek}
              onmousemove={handleSeekHover}
              onmouseleave={() => (hoverSeekTime = null)}
            >
              <!-- Hover timestamp preview badge -->
              {#if hoverSeekTime !== null}
                <div
                  class="absolute -top-7 -translate-x-1/2 px-2 py-0.5 rounded bg-zinc-900 border border-zinc-700 text-[10px] font-mono text-zinc-200 pointer-events-none shadow-lg z-30"
                  style="left: {hoverSeekPercent}%;"
                >
                  {msToTime(hoverSeekTime * 1000)}
                </div>
              {/if}

              <!-- Track -->
              <div class="h-1.5 group-hover/bar:h-2 bg-zinc-700/60 rounded-full relative overflow-hidden transition-all duration-150">
                <div
                  class="h-full bg-gradient-to-r from-indigo-500 to-indigo-400 rounded-full transition-all duration-75 relative"
                  style="width: {progressPercent}%;"
                ></div>
              </div>
            </div>

            <!-- Bottom Row: Controls -->
            <div class="flex items-center justify-between text-xs text-zinc-300">
              <!-- Left Controls: Play/Pause, Rewind, Forward, Volume, Time -->
              <div class="flex items-center gap-2 sm:gap-3">
                <!-- Play / Pause -->
                <button
                  class="p-1.5 rounded-lg hover:bg-zinc-800 text-zinc-200 hover:text-white transition-colors"
                  title={embeddedPlaying ? 'Pausar (Espaço)' : 'Reproduzir (Espaço)'}
                  onclick={toggleEmbeddedPlay}
                >
                  {#if embeddedPlaying}
                    <Pause class="w-4 h-4 fill-current" />
                  {:else}
                    <Play class="w-4 h-4 fill-current" />
                  {/if}
                </button>

                <!-- Rewind 10s -->
                <button
                  class="p-1.5 rounded-lg hover:bg-zinc-800 text-zinc-400 hover:text-zinc-200 transition-colors"
                  title="Voltar 10s (ou ← 5s)"
                  onclick={() => seekRelative(-10)}
                >
                  <RotateCcw class="w-3.5 h-3.5" />
                </button>

                <!-- Forward 10s -->
                <button
                  class="p-1.5 rounded-lg hover:bg-zinc-800 text-zinc-400 hover:text-zinc-200 transition-colors"
                  title="Avançar 10s (ou → 5s)"
                  onclick={() => seekRelative(10)}
                >
                  <RotateCw class="w-3.5 h-3.5" />
                </button>

                <!-- Volume & Audio Boost Control (0% - 300%) -->
                <div class="flex items-center gap-1.5 group/vol bg-zinc-900/70 px-2 py-0.5 rounded-lg border border-zinc-800/80">
                  <button
                    class="p-1 rounded-md hover:bg-zinc-800 transition-colors {isAudioBoosted ? 'text-amber-400 hover:text-amber-300' : 'text-zinc-400 hover:text-zinc-200'}"
                    title={embeddedMuted ? 'Desmutar (M)' : 'Mutar (M)'}
                    onclick={toggleMute}
                  >
                    {#if embeddedMuted || embeddedVolume === 0}
                      <VolumeX class="w-3.5 h-3.5" />
                    {:else}
                      <Volume2 class="w-3.5 h-3.5" />
                    {/if}
                  </button>
                  <input
                    type="range"
                    min="0"
                    max="3"
                    step="0.05"
                    value={embeddedMuted ? 0 : embeddedVolume}
                    title="Volume (0% a 300% com amplificação de áudio • Setas ↑/↓)"
                    class="w-20 sm:w-24 h-1 bg-zinc-700 rounded-lg cursor-pointer transition-opacity {isAudioBoosted ? 'accent-amber-400 opacity-100' : 'accent-indigo-500 opacity-80 group-hover/vol:opacity-100'}"
                    oninput={(e) => setVolume(parseFloat((e.target as HTMLInputElement).value))}
                  />
                  <button
                    class="font-mono text-[10px] px-1.5 py-0.5 rounded transition-colors min-w-[38px] text-center {
                      isAudioBoosted
                        ? 'bg-amber-500/20 text-amber-300 border border-amber-500/40 font-bold'
                        : 'text-zinc-400 hover:text-zinc-200 hover:bg-zinc-800'
                    }"
                    title={isAudioBoosted ? 'Áudio amplificado! Clique para voltar a 100%' : 'Clique para restaurar 100%'}
                    onclick={resetVolumeTo100}
                  >
                    {volumePercent}%
                  </button>
                </div>

                <!-- Time display -->
                <span class="font-mono text-zinc-400 text-[11px] ml-1">
                  <span class="text-zinc-200 font-semibold">{msToTime(embeddedCurrentTime * 1000)}</span>
                  <span class="text-zinc-600 mx-1">/</span>
                  <span>{msToTime(embeddedDuration * 1000)}</span>
                </span>
              </div>

              <!-- Right Controls: Speed Selector, Switch to MPC, Fullscreen -->
              <div class="flex items-center gap-2">
                <!-- Playback Speed Menu / Button -->
                <div class="relative">
                  <button
                    class="flex items-center gap-1 px-2.5 py-1 rounded-lg bg-zinc-800 hover:bg-zinc-700 text-zinc-200 font-mono text-[11px] border border-zinc-700/80 transition-colors shadow-sm"
                    title="Alterar velocidade de reprodução do vídeo"
                    onclick={() => (showSpeedMenu = !showSpeedMenu)}
                  >
                    <span>{embeddedRate}x</span>
                  </button>

                  <!-- Speed Menu Popover -->
                  {#if showSpeedMenu}
                    <div
                      class="absolute bottom-full right-0 mb-2 py-1 bg-zinc-900 border border-zinc-700/80 rounded-xl shadow-2xl flex flex-col min-w-[70px] z-50 overflow-hidden"
                    >
                      {#each availableSpeeds as s (s)}
                        <button
                          class="px-3 py-1.5 text-left text-xs font-mono transition-colors {
                            Math.abs(embeddedRate - s) < 0.05 ? 'bg-indigo-600 text-white font-semibold' : 'text-zinc-300 hover:bg-zinc-800'
                          }"
                          onclick={() => setEmbeddedSpeed(s)}
                        >
                          {s}x
                        </button>
                      {/each}
                    </div>
                  {/if}
                </div>

                <!-- Capture Frame Screenshot (Web Player) -->
                <button
                  class="p-1.5 rounded-lg hover:bg-zinc-800 text-zinc-400 hover:text-emerald-400 transition-colors"
                  title="Copiar print do frame atual para a área de transferência (F9 ou Alt+S)"
                  onclick={captureEmbeddedScreenshot}
                >
                  <Camera class="w-3.5 h-3.5" />
                </button>

                <!-- Switch to MPC Button -->
                <button
                  class="px-2.5 py-1 rounded-lg bg-zinc-800 hover:bg-zinc-700 text-zinc-300 hover:text-white text-[11px] border border-zinc-700/80 transition-colors flex items-center gap-1.5"
                  title="Alternar para o centro de comando MPC"
                  onclick={() => setDisplayMode('mpc')}
                >
                  <Tv class="w-3 h-3 text-indigo-400" />
                  <span>Modo MPC</span>
                </button>

                <!-- Fullscreen Button -->
                <button
                  class="p-1.5 rounded-lg hover:bg-zinc-800 text-zinc-300 hover:text-white transition-colors"
                  title={embeddedFullscreen ? 'Sair da tela cheia (F / Esc)' : 'Tela cheia (F)'}
                  onclick={toggleFullscreen}
                >
                  {#if embeddedFullscreen}
                    <Minimize class="w-4 h-4" />
                  {:else}
                    <Maximize class="w-4 h-4" />
                  {/if}
                </button>
              </div>
            </div>
          </div>
        {/if}
      </div>

      <!-- Área de Anotações (Abaixo da Janela do Player - Específica do Player Web) -->
      {#if !embeddedFullscreen}
        <div class="flex-1 p-6 max-w-5xl mx-auto w-full flex flex-col gap-4">
          <!-- Notes Card -->
          <div class="bg-zinc-900/90 border border-zinc-800 rounded-2xl p-5 shadow-lg flex flex-col gap-3">
            <!-- Notes Header -->
            <div class="flex flex-wrap items-center justify-between gap-3 pb-3 border-b border-zinc-800">
              <div class="flex items-center gap-2.5">
                <div class="p-2 rounded-xl bg-indigo-500/10 text-indigo-400 border border-indigo-500/20">
                  <FileText class="w-4 h-4" />
                </div>
                <div>
                  <h3 class="text-sm font-bold text-zinc-100 flex items-center gap-2">
                    <span>Anotações da Aula</span>
                    <span
                      class="text-[10px] font-normal px-2 py-0.5 rounded-full border flex items-center gap-1 {
                        courseStore.isSavingNote ? 'bg-amber-500/10 border-amber-500/30 text-amber-400' : 'bg-emerald-500/10 border-emerald-500/30 text-emerald-400'
                      }"
                    >
                      {#if courseStore.isSavingNote}
                        <RotateCcw class="w-2.5 h-2.5 animate-spin" />
                        <span>Salvando...</span>
                      {:else}
                        <Check class="w-2.5 h-2.5" />
                        <span>Salvo no disco</span>
                      {/if}
                    </span>
                  </h3>
                  <p class="text-[11px] text-zinc-400 truncate max-w-md">
                    {lesson?.cleanTitle || 'Nenhuma aula selecionada'}
                  </p>
                </div>
              </div>

              <!-- Notes Action Buttons -->
              <div class="flex items-center gap-2">
                <!-- Concluir Módulo Button -->
                {#if courseStore.activeModule}
                  <button
                    class="flex items-center gap-1.5 px-2.5 py-1.5 rounded-lg text-xs font-medium border transition-colors shadow-sm {
                      isCurrentModuleAllCompleted
                        ? 'bg-emerald-500/15 border-emerald-500/40 text-emerald-400'
                        : 'bg-zinc-800 hover:bg-zinc-700 text-zinc-300 hover:text-emerald-300 border-zinc-700/80'
                    }"
                    title={isCurrentModuleAllCompleted
                      ? `Desmarcar todas as aulas do módulo '${courseStore.activeModule.cleanTitle}'`
                      : `Marcar todas as aulas do módulo '${courseStore.activeModule.cleanTitle}' como concluídas`}
                    onclick={handleToggleCurrentModuleComplete}
                  >
                    <CheckCheck class="w-3.5 h-3.5" />
                    <span>{isCurrentModuleAllCompleted ? 'Módulo Concluído' : 'Concluir Módulo'}</span>
                  </button>
                {/if}

                <!-- Insert Timestamp Button -->
                <button
                  class="flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-xs font-semibold bg-indigo-600 hover:bg-indigo-500 text-white shadow-sm transition-all"
                  title="Inserir minutagem atual do vídeo nesta anotação"
                  onclick={insertCurrentTimestamp}
                >
                  <Clock class="w-3.5 h-3.5" />
                  <span>+ Minutagem ({msToTime(embeddedCurrentTime * 1000)})</span>
                </button>

                <!-- Copy Notes Button -->
                <button
                  class="flex items-center gap-1.5 px-2.5 py-1.5 rounded-lg text-xs font-medium bg-zinc-800 hover:bg-zinc-700 text-zinc-300 hover:text-white border border-zinc-700/80 transition-colors"
                  title="Copiar anotações para a área de transferência"
                  onclick={handleCopyNote}
                >
                  <Copy class="w-3.5 h-3.5" />
                  <span>Copiar</span>
                </button>

                <!-- Export Notes Button -->
                <button
                  class="flex items-center gap-1.5 px-2.5 py-1.5 rounded-lg text-xs font-medium bg-zinc-800 hover:bg-zinc-700 text-zinc-300 hover:text-white border border-zinc-700/80 transition-colors"
                  title="Exportar anotações em arquivo .md para onde desejar"
                  onclick={handleExportNote}
                >
                  <Download class="w-3.5 h-3.5 text-indigo-400" />
                  <span>Exportar .md</span>
                </button>

                <!-- Clear Notes Button -->
                {#if courseStore.activeNoteContent}
                  <button
                    class="flex items-center gap-1 px-2.5 py-1.5 rounded-lg text-xs font-medium text-zinc-500 hover:text-rose-400 hover:bg-rose-500/10 transition-colors"
                    title="Limpar anotações desta aula"
                    onclick={handleClearNote}
                  >
                    <Trash2 class="w-3.5 h-3.5" />
                  </button>
                {/if}
              </div>
            </div>

            <!-- Notes Textarea -->
            <div class="relative flex flex-col">
              <textarea
                bind:this={notesTextareaRef}
                value={courseStore.activeNoteContent}
                placeholder="Digite aqui suas anotações para esta aula (resumos, conceitos importantes, dúvidas ou trechos de código)... Tudo é salvo automaticamente em tempo real no arquivo Markdown (.md) do curso."
                class="w-full min-h-[170px] max-h-[360px] bg-zinc-950/70 border border-zinc-800 focus:border-indigo-500 rounded-xl p-4 text-xs sm:text-sm text-zinc-200 placeholder-zinc-500 leading-relaxed font-sans outline-none transition-colors resize-y shadow-inner"
                oninput={handleNoteInput}
              ></textarea>
            </div>

            <!-- Interactive Timestamp Pills (if any timestamps found in notes) -->
            {#if parsedTimestamps.length > 0}
              <div class="flex flex-wrap items-center gap-2 pt-1 text-xs">
                <span class="text-[11px] text-zinc-400 font-medium flex items-center gap-1">
                  <Clock class="w-3 h-3 text-indigo-400" />
                  Pular vídeo para:
                </span>
                {#each parsedTimestamps as ts (ts.raw)}
                  <button
                    class="px-2 py-0.5 rounded-md bg-indigo-500/10 hover:bg-indigo-500/20 text-indigo-300 border border-indigo-500/30 font-mono text-xs transition-colors flex items-center gap-1 shadow-sm"
                    title={`Pular vídeo diretamente para ${ts.raw}`}
                    onclick={() => jumpToTimestamp(ts.seconds)}
                  >
                    <Play class="w-2.5 h-2.5 fill-current" />
                    <span>{ts.raw}</span>
                  </button>
                {/each}
              </div>
            {/if}

            <div class="text-[11px] text-zinc-500 flex items-center justify-between pt-1 border-t border-zinc-800/60">
              <span>💡 Dica: Salvo automaticamente em <span class="font-mono text-zinc-400">.course-hub/notes/{lesson?.id}.md</span></span>
              <span>{courseStore.activeNoteContent.length} caracteres</span>
            </div>
          </div>
        </div>
      {/if}
    </div>
  {/if}

  <!-- Floating Toast Notification -->
  {#if toastMessage}
    <div
      transition:fade={{ duration: 200 }}
      class="absolute bottom-6 right-6 px-4 py-2 bg-indigo-600 text-white text-xs font-semibold rounded-xl shadow-2xl z-50 flex items-center gap-2"
    >
      <CheckCircle2 class="w-4 h-4 text-emerald-300" />
      <span>{toastMessage}</span>
    </div>
  {/if}
</div>
