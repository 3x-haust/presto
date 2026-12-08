<script lang="ts">
  let { left, period = 30, size = 18 }: { left: number; period?: number; size?: number } = $props();
  const r = 7;
  const c = 2 * Math.PI * r;
  const frac = $derived(Math.max(0, Math.min(1, left / period)));
</script>

<svg width={size} height={size} viewBox="0 0 18 18" class:low={left <= 5}>
  <circle cx="9" cy="9" r={r} class="track" />
  <circle cx="9" cy="9" r={r} class="arc" stroke-dasharray={c} stroke-dashoffset={c * (1 - frac)} />
</svg>

<style>
  svg {
    transform: rotate(-90deg);
    flex: none;
  }
  circle {
    fill: none;
    stroke-width: 2.6;
  }
  .track {
    stroke: var(--border-strong);
  }
  .arc {
    stroke: var(--accent-press);
    stroke-linecap: round;
    transition: stroke-dashoffset 1s linear;
  }
  .low .arc {
    stroke: var(--warn);
  }
</style>
