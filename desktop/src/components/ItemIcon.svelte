<script lang="ts">
  import Icon from './Icon.svelte';
  import { kind } from '../lib/kinds';

  let { type, title = '', size = 28 }: { type: string; title?: string; size?: number } = $props();
  const meta = $derived(kind(type));
  const monogram = $derived(type === 'login' && title.trim().length > 0);
  const letter = $derived(Array.from(title.trim())[0]?.toUpperCase() ?? '');
</script>

<span class="tile" style="--s:{size}px">
  {#if monogram}
    <span class="letter">{letter}</span>
  {:else}
    <Icon name={meta.icon} size={Math.round(size * 0.6)} stroke={1.6} />
  {/if}
</span>

<style>
  .tile {
    width: var(--s);
    height: var(--s);
    flex: none;
    display: grid;
    place-items: center;
    border-radius: calc(var(--s) * 0.24);
    background: var(--tile);
    color: var(--tile-fg);
  }
  .letter {
    font-size: calc(var(--s) * 0.56);
    font-weight: var(--w-regular);
    line-height: 1;
  }
</style>
