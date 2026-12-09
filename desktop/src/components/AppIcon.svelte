<script lang="ts">
  let { name, icon = null, size = 28 }: { name: string; icon?: string | null; size?: number } = $props();
  const letter = $derived(Array.from(name.trim())[0]?.toUpperCase() ?? '');
</script>

{#if icon}
  <img src={icon} alt="" width={size} height={size} style="--s:{size}px" />
{:else}
  <span class="tile" style="--s:{size}px" aria-hidden="true">{letter}</span>
{/if}

<style>
  img {
    flex: none;
    display: block;
    width: var(--s);
    height: var(--s);
    object-fit: contain;
  }
  .tile {
    flex: none;
    width: var(--s);
    height: var(--s);
    display: grid;
    place-items: center;
    border-radius: calc(var(--s) * 0.25);
    background: var(--kind-bg);
    color: var(--kind-fg);
    font-size: calc(var(--s) * 0.48);
    font-weight: var(--w-semibold);
    box-shadow: var(--kind-edge);
  }
</style>
