<script lang="ts">
  import Icon from './Icon.svelte';
  import { kind } from '../lib/kinds';
  import { siteIcon } from '../lib/site-icons';

  let {
    type,
    title = '',
    sites = [],
    size = 28,
    fav = false,
  }: { type: string; title?: string; sites?: string[]; size?: number; fav?: boolean } = $props();
  const meta = $derived(kind(type));
  const brand = $derived(sites.map((s) => siteIcon(s)).find((x) => x) ?? null);
  const monogram = $derived(type === 'login' && title.trim().length > 0);
  const letter = $derived(Array.from(title.trim())[0]?.toUpperCase() ?? '');
  const inky = $derived.by(() => {
    const m = /^#?([0-9a-f]{6})$/i.exec(brand?.hex ?? '');
    if (!m) return false;
    const n = parseInt(m[1], 16);
    return 0.2126 * (n >> 16) + 0.7152 * ((n >> 8) & 255) + 0.0722 * (n & 255) < 48;
  });
  const star = $derived(Math.max(11, Math.round(size * 0.4)));
</script>

<span class="wrap" style="--s:{size}px;--st:{star}px">
  {#if brand}
    <span class="tile brand" class:light={brand.light} class:inky style="--b:{brand.hex}">
      <svg viewBox="0 0 24 24" width={Math.round(size * 0.58)} height={Math.round(size * 0.58)} aria-hidden="true"><path d={brand.path} /></svg>
    </span>
  {:else}
    <span class="tile">
      {#if monogram}
        <span class="letter">{letter}</span>
      {:else}
        <Icon name={meta.icon} size={Math.round(size * 0.58)} stroke={1.9} />
      {/if}
    </span>
  {/if}
  {#if fav}
    <svg class="star" viewBox="0 0 24 24" aria-hidden="true"><path d="m12 3.2 2.7 5.5 6 .9-4.35 4.25 1.03 6L12 17l-5.38 2.85 1.03-6L3.3 9.6l6-.9z" /></svg>
  {/if}
</span>

<style>
  .wrap {
    position: relative;
    flex: none;
    width: var(--s);
    height: var(--s);
  }
  .tile {
    width: 100%;
    height: 100%;
    display: grid;
    place-items: center;
    border-radius: calc(var(--s) * 0.25);
    background: var(--kind-bg);
    color: var(--kind-fg);
    box-shadow: var(--kind-edge);
  }
  .brand {
    background: var(--b);
    color: #fff;
    box-shadow:
      inset 0 1px 0 rgba(255, 255, 255, 0.18),
      inset 0 0 0 0.5px var(--tile-ring);
  }
  .brand.light {
    color: #1c1c1a;
  }
  @media (prefers-color-scheme: dark) {
    .brand.inky {
      background: var(--kind-bg);
      color: var(--kind-fg);
      box-shadow: var(--kind-edge);
    }
  }
  .brand svg {
    display: block;
    fill: currentColor;
  }
  .letter {
    font-size: calc(var(--s) * 0.5);
    font-weight: var(--w-semibold);
    line-height: 1;
  }
  .star {
    position: absolute;
    right: calc(var(--st) * -0.32);
    bottom: calc(var(--st) * -0.3);
    width: var(--st);
    height: var(--st);
    fill: var(--star);
    stroke: var(--ring, var(--bg));
    stroke-width: 3;
    stroke-linejoin: round;
    paint-order: stroke;
  }
</style>
