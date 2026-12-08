<script lang="ts">
  import { t, type Key } from '../lib/i18n';
  let { score, label = true }: { score: number; label?: boolean } = $props();
  const tone = $derived(score <= 1 ? 'danger' : score === 2 ? 'warn' : 'ok');
  const r = 5.5;
  const c = 2 * Math.PI * r;
  const frac = $derived(Math.max(0.12, Math.min(1, (score + 1) / 5)));
</script>

<span class="strength {tone}">
  {#if label}<span class="text">{t(`detail.strength${score}` as Key)}</span>{/if}
  <svg width="14" height="14" viewBox="0 0 14 14" aria-hidden="true">
    <circle cx="7" cy="7" r={r} class="track" />
    <circle cx="7" cy="7" r={r} class="arc" stroke-dasharray={c} stroke-dashoffset={c * (1 - frac)} />
  </svg>
</span>

<style>
  .strength {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: var(--text-sm);
    color: var(--fg-2);
    white-space: nowrap;
  }
  svg {
    flex: none;
    transform: rotate(-90deg);
  }
  circle {
    fill: none;
    stroke-width: 2.2;
  }
  .track {
    stroke: var(--border);
  }
  .arc {
    stroke-linecap: round;
    transition: stroke-dashoffset var(--dur-slow) var(--ease);
  }
  .ok .arc {
    stroke: var(--accent-press);
  }
  .warn .arc {
    stroke: var(--warn);
  }
  .danger .arc {
    stroke: var(--danger);
  }
  .danger .text {
    color: var(--danger);
  }
</style>
