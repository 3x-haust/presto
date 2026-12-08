<script lang="ts">
  import { t, type Key } from '../lib/i18n';
  let { score, label = true }: { score: number; label?: boolean } = $props();
  const tone = $derived(score <= 1 ? 'danger' : score === 2 ? 'warn' : 'ok');
</script>

<span class="strength {tone}">
  <span class="bars">
    {#each [0, 1, 2, 3] as i}<span class:on={i < Math.max(score, 1)}></span>{/each}
  </span>
  {#if label}<span class="text">{t(`detail.strength${score}` as Key)}</span>{/if}
</span>

<style>
  .strength {
    display: inline-flex;
    align-items: center;
    gap: var(--sp-2);
    font-size: var(--text-xs);
    font-weight: var(--w-medium);
  }
  .bars {
    display: inline-flex;
    gap: 3px;
  }
  .bars span {
    width: 10px;
    height: 3px;
    border-radius: var(--r-full);
    background: var(--border-strong);
    transition: background var(--dur) var(--ease);
  }
  .danger {
    color: var(--danger);
  }
  .warn {
    color: var(--warn);
  }
  .ok {
    color: var(--accent-text);
  }
  .bars span.on {
    background: currentColor;
  }
  .ok .bars span.on {
    background: var(--accent-press);
  }
</style>
