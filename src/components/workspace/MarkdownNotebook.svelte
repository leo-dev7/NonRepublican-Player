<script lang="ts">
  import { Marked } from 'marked'
  import { markedHighlight } from 'marked-highlight'
  import hljs from 'highlight.js/lib/common'
  import { Clock, Bold, Italic, Code, Heading2 } from 'lucide-svelte'
  import { useTimeFormat } from '../../composables/useTimeFormat'
  import { useMarkdownShortcuts } from '../../composables/useMarkdownShortcuts'
  import type { Course, Lesson } from '@shared/types/course'

  interface Props {
    content?: string
    lesson?: Lesson | null
    course?: Course | null
    mpcPositionMs?: number
    onUpdateContent?: (value: string) => void
    onSeek?: (ms: number) => void
  }

  let {
    content = '',
    lesson = null,
    course = null,
    mpcPositionMs = 0,
    onUpdateContent,
    onSeek
  }: Props = $props()

  const { timestampToMs } = useTimeFormat()
  const mdShortcuts = useMarkdownShortcuts()
  let textareaRef = $state<HTMLTextAreaElement | null>(null)
  let mode = $state<'split' | 'edit' | 'preview'>('split')

  const marked = new Marked(
    markedHighlight({
      emptyLangClass: 'hljs',
      langPrefix: 'hljs language-',
      highlight(code, lang) {
        const language = hljs.getLanguage(lang) ? lang : 'plaintext'
        return hljs.highlight(code, { language }).value
      }
    })
  )

  let renderedHtml = $derived.by(() => {
    let html = marked.parse(content || '') as string
    html = html.replace(
      /\[(\d{1,2}:\d{2}(?::\d{2})?)\]/g,
      '<button class="timestamp-link" data-ts="$1">⏱ [$1]</button>'
    )
    return html
  })

  function handlePreviewClick(e: MouseEvent) {
    const target = (e.target as HTMLElement).closest('.timestamp-link') as HTMLElement | null
    if (target) {
      const ts = target.getAttribute('data-ts')
      if (ts) {
        onSeek?.(timestampToMs(ts))
      }
    }
  }

  function insertTimestamp() {
    if (!textareaRef) return
    const newContent = mdShortcuts.insertTimestamp(textareaRef, mpcPositionMs)
    onUpdateContent?.(newContent)
  }

  function wrapWith(wrapper: string) {
    if (!textareaRef) return
    const newContent = mdShortcuts.wrapSelection(textareaRef, wrapper)
    onUpdateContent?.(newContent)
  }

  function insertHeading() {
    if (!textareaRef) return
    const newContent = mdShortcuts.insertAtCursor(textareaRef, '\n### ')
    onUpdateContent?.(newContent)
  }

  function handleInput(e: Event) {
    onUpdateContent?.((e.target as HTMLTextAreaElement).value)
  }
</script>

<div class="flex flex-col h-full bg-zinc-950 overflow-hidden">
  <!-- Toolbar -->
  <div class="flex items-center gap-1.5 px-3 py-1.5 border-b border-zinc-800 bg-zinc-900/60 shrink-0">
    <button
      class="p-1.5 rounded-lg text-zinc-400 hover:text-indigo-400 hover:bg-zinc-800 transition-colors"
      title="Inserir Timestamp Atual"
      onclick={insertTimestamp}
    >
      <Clock class="w-4 h-4" />
    </button>
    <button
      class="p-1.5 rounded-lg text-zinc-400 hover:text-white hover:bg-zinc-800 transition-colors"
      title="Negrito"
      onclick={() => wrapWith('**')}
    >
      <Bold class="w-4 h-4" />
    </button>
    <button
      class="p-1.5 rounded-lg text-zinc-400 hover:text-white hover:bg-zinc-800 transition-colors"
      title="Itálico"
      onclick={() => wrapWith('*')}
    >
      <Italic class="w-4 h-4" />
    </button>
    <button
      class="p-1.5 rounded-lg text-zinc-400 hover:text-white hover:bg-zinc-800 transition-colors"
      title="Código"
      onclick={() => wrapWith('`')}
    >
      <Code class="w-4 h-4" />
    </button>
    <button
      class="p-1.5 rounded-lg text-zinc-400 hover:text-white hover:bg-zinc-800 transition-colors"
      title="Título"
      onclick={insertHeading}
    >
      <Heading2 class="w-4 h-4" />
    </button>

    <div class="flex-1" />

    <!-- Mode Selector -->
    <div class="flex items-center bg-zinc-800/80 p-0.5 rounded-lg border border-zinc-700/60 text-xs">
      <button
        class="px-2 py-0.5 rounded transition-colors {mode === 'edit' ? 'bg-indigo-600 text-white' : 'text-zinc-400 hover:text-zinc-200'}"
        onclick={() => (mode = 'edit')}
      >
        Editar
      </button>
      <button
        class="px-2 py-0.5 rounded transition-colors {mode === 'split' ? 'bg-indigo-600 text-white' : 'text-zinc-400 hover:text-zinc-200'}"
        onclick={() => (mode = 'split')}
      >
        Lado a Lado
      </button>
      <button
        class="px-2 py-0.5 rounded transition-colors {mode === 'preview' ? 'bg-indigo-600 text-white' : 'text-zinc-400 hover:text-zinc-200'}"
        onclick={() => (mode = 'preview')}
      >
        Visualizar
      </button>
    </div>
  </div>

  <!-- Editor / Preview Area -->
  <div class="flex-1 flex overflow-hidden">
    <!-- Editor -->
    {#if mode === 'edit' || mode === 'split'}
      <div
        class="h-full overflow-hidden flex flex-col {mode === 'split' ? 'w-1/2 border-r border-zinc-800' : 'w-full'}"
      >
        <textarea
          bind:this={textareaRef}
          value={content}
          class="flex-1 w-full resize-none bg-zinc-950 text-sm text-zinc-200 font-mono leading-relaxed p-4 focus:outline-none placeholder-zinc-600 overflow-y-auto"
          placeholder="Escreva suas anotações para esta aula... Use atalhos ou clique em ⏱ para inserir timestamps clicáveis [mm:ss]."
          spellcheck="false"
          oninput={handleInput}
        />
      </div>
    {/if}

    <!-- Preview -->
    {#if mode === 'preview' || mode === 'split'}
      <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
      <div
        class="h-full overflow-y-auto p-5 {mode === 'split' ? 'w-1/2' : 'w-full'}"
        onclick={handlePreviewClick}
      >
        {#if content && content.trim().length > 0}
          <div class="prose prose-invert prose-zinc max-w-none text-sm leading-relaxed">
            <!-- eslint-disable-next-line svelte/no-at-html-tags -->
            {@html renderedHtml}
          </div>
        {:else}
          <div class="text-xs text-zinc-600 italic">
            Nenhuma anotação ainda. Escreva no editor à esquerda ou use Alt+S / Alt+B no teclado enquanto assiste no MPC.
          </div>
        {/if}
      </div>
    {/if}
  </div>
</div>

<style>
  :global(.timestamp-link) {
    display: inline-flex;
    align-items: center;
    gap: 0.25rem;
    padding: 0.125rem 0.375rem;
    background-color: rgba(99, 102, 241, 0.15);
    color: #818cf8;
    border-radius: 0.25rem;
    font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
    font-size: 0.75rem;
    font-weight: 500;
    transition: all 0.15s ease-in-out;
    cursor: pointer;
    border: 1px solid rgba(99, 102, 241, 0.25);
  }
  :global(.timestamp-link:hover) {
    background-color: rgba(99, 102, 241, 0.3);
    color: #a5b4fc;
    border-color: rgba(99, 102, 241, 0.5);
    transform: translateY(-1px);
  }
</style>

