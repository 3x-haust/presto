<script lang="ts">
  let { words }: { words: string[] } = $props();
</script>

<ol class="grid selectable">
  {#each words as w, i}
    <li style="--i:{i}"><span class="n">{String(i + 1).padStart(2, '0')}</span><span class="w mono">{w}</span></li>
  {/each}
</ol>

<style>
  .grid {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: var(--sp-2);
    margin: 0;
    padding: var(--sp-3);
    list-style: none;
    border-radius: var(--r-lg);
    background: var(--bg-sunken);
  }
  li {
    display: flex;
    align-items: baseline;
    gap: var(--sp-2);
    padding: var(--sp-2) var(--sp-3);
    border-radius: var(--r-md);
    background: var(--bg-elev);
    box-shadow: var(--shadow-sm);
    animation: rise var(--dur-slow) var(--ease-out) both;
    animation-delay: calc(var(--i) * 25ms);
  }
  .n {
    font-size: var(--text-xs);
    color: var(--fg-3);
    font-variant-numeric: tabular-nums;
  }
  .w {
    font-size: var(--text-md);
    font-weight: var(--w-medium);
    color: var(--fg);
  }
  @media (max-width: 420px) {
    .grid {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
  }
</style>
