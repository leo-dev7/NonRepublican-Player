<script lang="ts">
  import { Marked } from 'marked'
  import { markedHighlight } from 'marked-highlight'
  import hljs from 'highlight.js/lib/common'
  import { FolderOpen, FileCode, FileText, File, ExternalLink } from 'lucide-svelte'
  import type { Course, Lesson, Attachment, Module } from '@shared/types/course'
  import { CODE_EXTENSIONS, TEXT_READABLE_EXTENSIONS } from '@shared/constants/extensions'

  interface Props {
    course: Course | null
    lesson: Lesson | null
    selectedPath: string | null
  }

  let { course, lesson, selectedPath }: Props = $props()

  let fileContent = $state('')
  let isLoading = $state(false)
  let activeFile = $state<Attachment | null>(null)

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

  let attachments = $derived.by((): Attachment[] => {
    const list: Attachment[] = []
    if (lesson?.attachments) {
      list.push(...lesson.attachments)
    }
    if (course && lesson) {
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
      if (mod?.attachments) {
        list.push(...mod.attachments)
      }
    }
    if (course?.attachments) {
      list.push(...course.attachments)
    }
    return list
  })

  let isTextFile = $derived.by(() => {
    if (!activeFile) return false
    return TEXT_READABLE_EXTENSIONS.has(activeFile.extension.toLowerCase())
  })

  let isCodeFile = $derived.by(() => {
    if (!activeFile) return false
    return CODE_EXTENSIONS.has(activeFile.extension.toLowerCase())
  })

  let isPdf = $derived.by(() => {
    return activeFile?.extension.toLowerCase() === '.pdf'
  })

  let renderedContent = $derived.by(() => {
    if (!fileContent) return ''
    const ext = activeFile?.extension.toLowerCase() || ''
    if (ext === '.md' || ext === '.mdx') {
      return marked.parse(fileContent) as string
    }
    if (isCodeFile) {
      const rawLang = ext.replace('.', '')
      const lang = hljs.getLanguage(rawLang) ? rawLang : 'plaintext'
      return `<pre class="hljs leading-relaxed"><code>${hljs.highlight(fileContent, { language: lang }).value}</code></pre>`
    }
    return `<pre class="whitespace-pre-wrap font-mono text-xs text-zinc-300 leading-relaxed">${fileContent}</pre>`
  })

  async function openFile(attachment: Attachment) {
    activeFile = attachment
    if (TEXT_READABLE_EXTENSIONS.has(attachment.extension.toLowerCase())) {
      isLoading = true
      try {
        fileContent = await window.api.readTextFile({ filePath: attachment.absolutePath })
      } catch {
        fileContent = '// Erro ao ler o conteúdo do arquivo.'
      } finally {
        isLoading = false
      }
    } else {
      fileContent = ''
    }
  }

  $effect(() => {
    if (selectedPath) {
      const att = attachments.find((a) => a.absolutePath === selectedPath)
      if (att) {
        openFile(att)
      }
    } else if (attachments.length > 0 && !activeFile) {
      openFile(attachments[0])
    }
  })

  $effect(() => {
    if (lesson) {
      if (lesson.attachments && lesson.attachments.length > 0) {
        openFile(lesson.attachments[0])
      } else {
        activeFile = null
        fileContent = ''
      }
    }
  })

  function openInExplorer(path: string) {
    window.api.openInExplorer(path)
  }

  function openFileExternal(path: string) {
    window.api.openPath(path)
  }
</script>

<div class="flex h-full bg-zinc-950 overflow-hidden">
  <!-- Attachments Sidebar -->
  <div class="w-56 shrink-0 border-r border-zinc-800 bg-zinc-900/40 flex flex-col overflow-hidden">
    <div class="px-3 py-2 border-b border-zinc-800 text-[11px] font-semibold text-zinc-400 uppercase tracking-wider">
      Arquivos da Aula
    </div>
    <div class="flex-1 overflow-y-auto py-1">
      {#if attachments.length === 0}
        <div class="p-4 text-xs text-zinc-500 text-center">
          Nenhum material de apoio encontrado para esta aula.
        </div>
      {:else}
        {#each attachments as att (att.id)}
          {@const Icon = att.kind === 'code' ? FileCode : att.kind === 'pdf' ? FileText : File}
          <button
            class="w-full flex items-center gap-2 px-3 py-2 text-left text-xs transition-colors group {
              activeFile?.id === att.id
                ? 'bg-zinc-800 text-indigo-400 font-medium'
                : 'text-zinc-400 hover:bg-zinc-800/40 hover:text-zinc-200'
            }"
            onclick={() => openFile(att)}
          >
            <Icon
              class="w-3.5 h-3.5 shrink-0 {activeFile?.id === att.id ? 'text-indigo-400' : 'text-zinc-500'}"
            />
            <span class="truncate flex-1">{att.filename}</span>
          </button>
        {/each}
      {/if}
    </div>
  </div>

  <!-- Viewer Area -->
  <div class="flex-1 flex flex-col overflow-hidden">
    {#if activeFile}
      <div
        class="flex items-center justify-between px-4 py-2 border-b border-zinc-800 bg-zinc-900/40 shrink-0"
      >
        <div class="flex items-center gap-2">
          <span class="text-xs font-mono text-zinc-300 font-medium">{activeFile.filename}</span>
          <span class="text-[10px] text-zinc-500 font-mono">
            ({Math.round(activeFile.sizeBytes / 1024)} KB)
          </span>
        </div>
        <button
          class="inline-flex items-center gap-1.5 px-2.5 py-1 text-xs text-zinc-400 hover:text-zinc-100 bg-zinc-800/60 hover:bg-zinc-800 rounded transition-colors"
          onclick={() => openInExplorer(activeFile!.absolutePath)}
        >
          <FolderOpen class="w-3.5 h-3.5" />
          <span>Abrir no Explorer</span>
        </button>
      </div>
    {/if}

    <div class="flex-1 overflow-auto p-4">
      {#if !activeFile}
        <div class="flex items-center justify-center h-full text-zinc-500 text-xs">
          Selecione um anexo à esquerda para visualizar
        </div>
      {:else if isLoading}
        <div class="flex items-center justify-center h-full text-zinc-500 text-xs">
          Carregando arquivo...
        </div>
      {:else if isPdf}
        <div class="h-full w-full flex flex-col items-center justify-center text-center gap-3">
          <FileText class="w-12 h-12 text-rose-500/80" />
          <p class="text-sm text-zinc-300">Documento PDF: {activeFile.filename}</p>
          <div class="flex items-center gap-2">
            <button
              class="px-4 py-2 bg-indigo-600 hover:bg-indigo-500 text-white text-xs font-semibold rounded-lg transition-colors flex items-center gap-2"
              onclick={() => openFileExternal(activeFile!.absolutePath)}
            >
              <ExternalLink class="w-3.5 h-3.5" />
              <span>Abrir PDF no Leitor Padrão</span>
            </button>
            <button
              class="px-3 py-2 bg-zinc-800 hover:bg-zinc-700 text-zinc-300 text-xs font-medium rounded-lg transition-colors flex items-center gap-2"
              onclick={() => openInExplorer(activeFile!.absolutePath)}
            >
              <FolderOpen class="w-3.5 h-3.5" />
              <span>Mostrar no Explorer</span>
            </button>
          </div>
        </div>
      {:else if isTextFile || isCodeFile}
        <div class="prose prose-invert max-w-none text-xs">
          <!-- eslint-disable-next-line svelte/no-at-html-tags -->
          {@html renderedContent}
        </div>
      {:else}
        <div class="flex flex-col items-center justify-center h-full gap-3 text-zinc-500">
          <File class="w-12 h-12 text-zinc-600" />
          <p class="text-sm text-zinc-300">{activeFile.filename}</p>
          <div class="flex items-center gap-2">
            <button
              class="px-4 py-2 bg-indigo-600 hover:bg-indigo-500 text-white text-xs font-semibold rounded-lg transition-colors flex items-center gap-2"
              onclick={() => openFileExternal(activeFile!.absolutePath)}
            >
              <ExternalLink class="w-3.5 h-3.5" />
              <span>Abrir Arquivo</span>
            </button>
            <button
              class="px-3 py-2 bg-zinc-800 hover:bg-zinc-700 text-zinc-300 text-xs font-medium rounded-lg transition-colors flex items-center gap-2"
              onclick={() => openInExplorer(activeFile!.absolutePath)}
            >
              <FolderOpen class="w-3.5 h-3.5" />
              <span>Mostrar no Explorer</span>
            </button>
          </div>
        </div>
      {/if}
    </div>
  </div>
</div>

