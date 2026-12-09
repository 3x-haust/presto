<script lang="ts">
  import { onMount } from 'svelte';
  import { inTauri } from '../lib/api';
  import { t } from '../lib/i18n';
  import { platform } from '../lib/platform';
  import symbol from '../assets/symbol.svg?raw';

  const mark = symbol.replace(/width="[\d.]+" height="[\d.]+"/, 'width="14" height="16" aria-hidden="true"').replaceAll('presto-sym', 'wb-sym');

  let maxed = $state(false);

  async function win() {
    const { getCurrentWindow } = await import('@tauri-apps/api/window');
    return getCurrentWindow();
  }

  onMount(() => {
    if (!inTauri) return;
    let off: (() => void) | undefined;
    (async () => {
      const w = await win();
      maxed = await w.isMaximized();
      off = await w.onResized(async () => (maxed = await w.isMaximized()));
    })();
    return () => off?.();
  });

  const minimize = async () => inTauri && (await win()).minimize();
  const toggle = async () => inTauri && (await win()).toggleMaximize();
  const close = async () => inTauri && (await win()).close();
</script>

<div class="bar {platform}" data-tauri-drag-region>
  {#if platform === 'windows'}<div class="title">{@html mark}<span>Presto</span></div>{/if}
  <div class="buttons">
    <button class="b" onclick={minimize} title={t('win.minimize')} aria-label={t('win.minimize')}>
      <svg viewBox="0 0 10 10" aria-hidden="true"><path d="M1 5.5h8" /></svg>
    </button>
    <button class="b" onclick={toggle} title={maxed ? t('win.restore') : t('win.maximize')} aria-label={maxed ? t('win.restore') : t('win.maximize')}>
      {#if maxed}
        <svg viewBox="0 0 10 10" aria-hidden="true"><path d="M3 3V1.6c0-.3.3-.6.6-.6h4.8c.3 0 .6.3.6.6v4.8c0 .3-.3.6-.6.6H7" /><rect x="1" y="3" width="6" height="6" rx=".6" /></svg>
      {:else if platform === 'linux'}
        <svg viewBox="0 0 10 10" aria-hidden="true"><rect x="1.5" y="1.5" width="7" height="7" rx="1" /></svg>
      {:else}
        <svg viewBox="0 0 10 10" aria-hidden="true"><rect x="1" y="1" width="8" height="8" rx=".8" /></svg>
      {/if}
    </button>
    <button class="b close" onclick={close} title={t('win.close')} aria-label={t('win.close')}>
      <svg viewBox="0 0 10 10" aria-hidden="true"><path d="M1.5 1.5l7 7M8.5 1.5l-7 7" /></svg>
    </button>
  </div>
</div>

<style>
  .bar {
    position: fixed;
    top: 0;
    left: 0;
    right: 0;
    height: var(--h-osbar);
    z-index: 40;
    display: flex;
    justify-content: flex-end;
    pointer-events: none;
  }
  .bar::before {
    content: '';
    position: absolute;
    inset: 0;
    pointer-events: auto;
  }
  .title {
    position: relative;
    margin-right: auto;
    display: flex;
    align-items: center;
    gap: 8px;
    padding-left: 14px;
    font-size: 12px;
    color: var(--fg-2);
    pointer-events: none;
  }
  .title :global(svg) {
    display: block;
  }
  .buttons {
    position: relative;
    display: flex;
    height: 100%;
    pointer-events: auto;
  }
  .b {
    display: grid;
    place-items: center;
    border: 0;
    background: transparent;
    color: var(--fg);
    cursor: default;
  }
  svg {
    width: 10px;
    height: 10px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1;
    vector-effect: non-scaling-stroke;
  }

  .windows .b {
    width: 46px;
    height: 100%;
    transition: background var(--dur-fast) var(--ease);
  }
  .windows .b:hover {
    background: var(--bg-hover);
  }
  .windows .b:active {
    background: var(--bg-press);
  }
  .windows .close:hover {
    background: #c42b1c;
    color: #fff;
  }
  .windows .close:active {
    background: #b3271a;
    color: #fff;
  }

  .linux .buttons {
    align-items: center;
    gap: 13px;
    padding: 0 12px;
  }
  .linux .b {
    width: 24px;
    height: 24px;
    border-radius: 50%;
    background: color-mix(in srgb, var(--fg) 9%, transparent);
    transition: background var(--dur-fast) var(--ease);
  }
  .linux .b:hover {
    background: color-mix(in srgb, var(--fg) 15%, transparent);
  }
  .linux .b:active {
    background: color-mix(in srgb, var(--fg) 22%, transparent);
  }
  .linux svg {
    width: 8px;
    height: 8px;
    stroke-width: 1.6;
  }
</style>
