<script lang="ts">
  import Icon from './Icon.svelte';
  import { kind } from '../lib/kinds';
  import { siteIcon } from '../lib/site-icons';

  let { type, title = '', sites = [], size = 28 }: { type: string; title?: string; sites?: string[]; size?: number } = $props();
  const meta = $derived(kind(type));
  const brand = $derived(sites.map((s) => siteIcon(s)).find((x) => x) ?? null);
  const monogram = $derived(type === 'login' && title.trim().length > 0);
  const letter = $derived(Array.from(title.trim())[0]?.toUpperCase() ?? '');
</script>

{#if brand}
  <span class="tile brand" class:light={brand.light} style="--s:{size}px;--b:{brand.hex}">
    <svg viewBox="0 0 24 24" width={Math.round(size * 0.58)} height={Math.round(size * 0.58)} aria-hidden="true"><path d={brand.path} /></svg>
  </span>
{:else}
  <span class="tile" style="--s:{size}px">
    {#if monogram}
      <span class="letter">{letter}</span>
    {:else}
      <Icon name={meta.icon} size={Math.round(size * 0.6)} stroke={1.6} />
    {/if}
  </span>
{/if}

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
  .brand {
    background: var(--b);
    color: #fff;
    box-shadow: inset 0 0 0 0.5px var(--tile-ring);
  }
  .brand.light {
    color: #1c1c1a;
  }
  .brand svg {
    display: block;
    fill: currentColor;
  }
  .letter {
    font-size: calc(var(--s) * 0.56);
    font-weight: var(--w-regular);
    line-height: 1;
  }
</style>
