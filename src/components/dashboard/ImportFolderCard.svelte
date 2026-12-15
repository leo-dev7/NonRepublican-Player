<script lang="ts">
  import { FolderPlus, Loader2 } from 'lucide-svelte'
  import { useCourseStore } from '../../stores/courseStore'

  interface Props {
    onImported?: (courseId: string) => void
  }

  let { onImported }: Props = $props()

  const courseStore = useCourseStore()
  let importing = $state(false)

  async function handleImport() {
    if (importing) return
    importing = true
    try {
      const folderPath = await window.api.selectFolder()
      if (folderPath) {
        const course = await courseStore.importCourse(folderPath)
        if (course) {
          onImported?.(course.id)
        }
      }
    } catch (e) {
      console.error('Import failed:', e)
    } finally {
      importing = false
    }
  }
</script>

<button
  class="inline-flex items-center gap-2 px-3.5 py-2 bg-indigo-600 hover:bg-indigo-500 active:scale-95 text-sm font-medium text-white rounded-lg transition-all shadow-sm"
  disabled={importing}
  onclick={handleImport}
>
  {#if importing}
    <Loader2 class="w-4 h-4 animate-spin" />
  {:else}
    <FolderPlus class="w-4 h-4" />
  {/if}
  <span>{importing ? 'Importando...' : 'Importar Pasta'}</span>
</button>

