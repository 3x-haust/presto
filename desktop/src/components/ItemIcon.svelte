<script lang="ts">
  import Icon from './Icon.svelte';
  import { hueFor, kind } from '../lib/kinds';

  let { type, title = '', size = 32 }: { type: string; title?: string; size?: number } = $props();
  const meta = $derived(kind(type));
  const monogram = $derived(type === 'login' && title.trim().length > 0);
  const hue = $derived(monogram ? hueFor(title.trim().toLowerCase()) : meta.hue);
  const letter = $derived(Array.from(title.trim())[0]?.toUpperCase() ?? '');
</script>

<span class="tile" style="--hue:{hue}; --s:{size}px">
  {#if monogram}
    <span class="letter">{letter}</span>
  {:else}
    <Icon name={meta.icon} size={Math.round(size * 0.56)} stroke={1.8} />
  {/if}
</span>

<style>
  .tile {
    width: var(--s);
    height: var(--s);
    flex: none;
    display: grid;
    place-items: center;
    border-radius: calc(var(--s) * 0.28);
    background: color-mix(in srgb, var(--hue) 15%, transparent);
    color: var(--hue);
  }
  .letter {
    font-size: calc(var(--s) * 0.46);
    font-weight: var(--w-semibold);
    line-height: 1;
  }
</style>
