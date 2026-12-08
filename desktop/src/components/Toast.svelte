<script lang="ts">
  import Icon from './Icon.svelte';
  import { app } from '../lib/state.svelte';
</script>

{#if app.toast}
  {#key app.toast.id}
    <div class="toast {app.toast.tone}" role="status">
      <Icon name={app.toast.tone === 'error' ? 'alert' : app.toast.tone === 'info' ? 'info' : 'check'} size={15} stroke={2} />
      <span class="text">
        <span>{app.toast.text}</span>
        {#if app.toast.sub}<span class="sub">{app.toast.sub}</span>{/if}
      </span>
      {#if app.toast.seconds}<i class="bar" style="--t:{app.toast.seconds}s"></i>{/if}
    </div>
  {/key}
{/if}

<style>
  .toast {
    position: fixed;
    left: var(--toast-x, 50%);
    bottom: var(--sp-6);
    z-index: 80;
    display: flex;
    align-items: center;
    gap: var(--sp-2);
    max-width: min(520px, calc(100vw - 32px));
    overflow: hidden;
    padding: 7px var(--sp-3);
    border-radius: var(--r-lg);
    background: var(--fg);
    color: var(--bg);
    font-size: var(--text-md);
    box-shadow: var(--shadow-md);
    transform: translateX(-50%);
    animation: toast-in var(--dur-slow) var(--ease-out);
  }
  .toast.ok > :global(svg) {
    color: var(--toast-ok);
  }
  .text {
    display: flex;
    flex-direction: column;
    line-height: 1.3;
  }
  .sub {
    font-size: var(--text-xs);
    opacity: 0.7;
  }
  .bar {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 0;
    height: 2px;
    background: var(--toast-ok);
    transform-origin: left;
    animation: drain var(--t) linear forwards;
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
  @keyframes drain {
    to {
      transform: scaleX(0);
    }
  }
</style>
