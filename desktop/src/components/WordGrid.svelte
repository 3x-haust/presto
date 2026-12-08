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
    gap: 0 var(--sp-4);
    margin: 0;
    padding: var(--sp-2) var(--sp-4);
    list-style: none;
    border-radius: var(--r-xl);
    background: var(--bg-elev);
    box-shadow: 0 0 0 1px var(--border);
  }
  li {
    display: flex;
    align-items: baseline;
    gap: var(--sp-2);
    padding: 6px 0;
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
