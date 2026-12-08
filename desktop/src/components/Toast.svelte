<script lang="ts">
  import Icon from './Icon.svelte';
  import { app } from '../lib/state.svelte';
</script>

{#if app.toast}
  {#key app.toast.id}
    <div class="toast {app.toast.tone}" role="status">
      <Icon name={app.toast.tone === 'error' ? 'alert' : app.toast.tone === 'info' ? 'info' : 'check'} size={15} stroke={2} />
      <span>{app.toast.text}</span>
    </div>
  {/key}
{/if}

<style>
  .toast {
    position: fixed;
    left: 50%;
    bottom: var(--sp-6);
    z-index: 80;
    display: flex;
    align-items: center;
    gap: var(--sp-2);
    max-width: min(520px, calc(100vw - 32px));
    padding: 7px var(--sp-3);
    border-radius: var(--r-lg);
    background: var(--fg);
    color: var(--bg);
    font-size: var(--text-md);
    box-shadow: var(--shadow-md);
    transform: translateX(-50%);
    animation: toast-in var(--dur-slow) var(--ease-out);
  }
  .error :global(svg) {
    color: var(--danger);
  }
  @keyframes toast-in {
    from {
      opacity: 0;
      transform: translate(-50%, 4px);
    }
  }
</style>
