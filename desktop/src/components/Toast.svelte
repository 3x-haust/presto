<script lang="ts">
  import { app } from '../lib/state.svelte';
</script>

{#if app.toast}
  {#key app.toast.id}
    <div class="toast" class:error={app.toast.tone === 'error'} role="status">{app.toast.text}</div>
  {/key}
{/if}

<style>
  .toast {
    position: fixed;
    left: var(--toast-x, 50%);
    bottom: var(--sp-6);
    z-index: 80;
    max-width: min(480px, calc(100vw - 32px));
    padding: 8px var(--sp-4);
    border-radius: var(--r-md);
    background: var(--bg-elev);
    color: var(--fg);
    font-size: var(--text-md);
    box-shadow: var(--shadow-md);
    transform: translateX(-50%);
    animation: fade-in var(--dur) var(--ease-out);
  }
  .error {
    color: var(--danger);
  }
</style>
