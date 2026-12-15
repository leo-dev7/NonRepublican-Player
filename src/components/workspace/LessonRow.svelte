<script lang="ts">
  import { Paperclip, StickyNote, Play } from 'lucide-svelte'
  import type { Lesson } from '@shared/types/course'
  import { useCourseStore } from '../../stores/courseStore'

  const courseStore = useCourseStore()

  interface Props {
    lesson: Lesson
    isActive?: boolean
    isPlaying?: boolean
    onSelect?: () => void
    onPlay?: () => void
    onToggleComplete?: (value: boolean) => void
    onOpenResource?: (path: string) => void
  }

  let {
    lesson,
    isActive = false,
    isPlaying = false,
    onSelect,
    onPlay,
    onToggleComplete,
    onOpenResource
  }: Props = $props()

  let miniProgress = $derived(
    lesson.durationMs <= 0
      ? 0
      : Math.min(100, Math.round((lesson.lastPositionMs / lesson.durationMs) * 100))
  )
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div
  class="flex items-center gap-2 px-2.5 py-1.5 rounded-lg cursor-pointer transition-all duration-150 group select-none text-xs relative {
    isActive
      ? 'bg-indigo-500/15 text-zinc-100 font-medium ring-1 ring-inset ring-indigo-500/30 shadow-sm'
      : 'text-zinc-400 hover:bg-zinc-800/50 hover:text-zinc-200'
  }"
  onclick={() => onSelect?.()}
  ondblclick={() => onPlay?.()}
>
  {#if isActive}
    <div class="absolute left-0 top-1.5 bottom-1.5 w-0.5 rounded-full bg-indigo-400"></div>
  {/if}
  <!-- Checkbox -->
  <button
    class="shrink-0 w-3.5 h-3.5 rounded border flex items-center justify-center transition-all {
      lesson.isCompleted
        ? 'bg-emerald-500 border-emerald-500'
        : 'border-zinc-600 hover:border-zinc-400 bg-zinc-900/50'
    }"
    title="Marcar como concluída"
    onclick={(e) => {
      e.stopPropagation()
      onToggleComplete?.(!lesson.isCompleted)
    }}
  >
    {#if lesson.isCompleted}
      <svg
        class="w-2.5 h-2.5 text-white"
        fill="none"
        viewBox="0 0 24 24"
        stroke="currentColor"
        stroke-width="3"
      >
        <path stroke-linecap="round" stroke-linejoin="round" d="M5 13l4 4L19 7" />
      </svg>
    {/if}
  </button>

  <!-- Title -->
  <span
    class="flex-1 truncate {
      lesson.isCompleted && !isActive ? 'line-through text-zinc-500' : ''
    } {
      isPlaying ? 'text-indigo-400 font-semibold' : ''
    }"
  >
    {lesson.cleanTitle}
  </span>

  <!-- Playing in MPC indicator -->
  {#if isPlaying}
    <div class="shrink-0 flex items-center gap-1" title="Reproduzindo no MPC">
      <span class="w-1.5 h-1.5 bg-indigo-400 rounded-full animate-ping"></span>
      <span class="w-1.5 h-1.5 bg-indigo-500 rounded-full"></span>
    </div>
  {:else}
    <!-- Play icon on hover -->
    <button
      class="shrink-0 p-1 rounded text-zinc-500 hover:text-white hover:bg-zinc-700/60 opacity-0 group-hover:opacity-100 transition-all"
      title={courseStore.playerMode === 'embedded' ? 'Reproduzir no Player Web' : 'Abrir no MPC'}
      onclick={(e) => {
        e.stopPropagation()
        onPlay?.()
      }}
    >
      <Play class="w-3 h-3 fill-current" />
    </button>
  {/if}

  <!-- Badges (attachments, notes) -->
  <div class="shrink-0 flex items-center gap-1.5">
    {#if lesson.attachments.length > 0}
      <span
        class="text-[10px] text-zinc-500 flex items-center gap-0.5"
        title="{lesson.attachments.length} materiais de apoio"
      >
        <Paperclip class="w-2.5 h-2.5" />
        {lesson.attachments.length}
      </span>
    {/if}
    {#if lesson.hasNotes}
      <StickyNote
        class="w-3 h-3 text-amber-500/70"
        title="Possui anotações"
      />
    {/if}
  </div>

  <!-- Mini Progress bar -->
  {#if miniProgress > 0 && !lesson.isCompleted}
    <div
      class="shrink-0 w-5 h-1 bg-zinc-800 rounded-full overflow-hidden"
      title="{miniProgress}% assistido"
    >
      <div
        class="h-full bg-indigo-500/70 rounded-full"
        style="width: {miniProgress}%"
      ></div>
    </div>
  {/if}
</div>
