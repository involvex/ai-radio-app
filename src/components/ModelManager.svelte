<script lang="ts">
import AndroidModelManager from './AndroidModelManager.svelte'
import DesktopModelManager from './DesktopModelManager.svelte'

const isAndroid = /android/i.test(navigator.userAgent)
</script>

{#if isAndroid}
  <AndroidModelManager />
{:else}
  <DesktopModelManager />
{/if}
