<script lang="ts">
  import { onMount } from 'svelte';
  import Icon from '../components/Icon.svelte';
  import Logo from '../components/Logo.svelte';
  import { api, inTauri, on } from '../lib/api';
  import { t } from '../lib/i18n';

  const q = new URLSearchParams(location.search);
  let granted = $state(q.get('granted') === '1');
  let dragging = $state(false);
  let leaving = $state(false);
  let sync = $state(0);

  function back(home: boolean) {
    leaving = true;
    setTimeout(() => api.buddyHide(home).catch(() => {}), 200);
  }

  function grab(e: PointerEvent) {
    e.preventDefault();
    dragging = true;
    api.buddyDrag().catch(() => {});
    const up = () => ((dragging = false), window.removeEventListener('pointerup', up), window.removeEventListener('blur', up));
    window.addEventListener('pointerup', up);
    window.addEventListener('blur', up);
    setTimeout(up, 4000);
  }

  onMount(() => {
    document.documentElement.style.background = 'transparent';
    document.body.style.background = 'transparent';
    if (!inTauri) return;
    const offs: (() => void)[] = [];
    on('buddy', () => {
      granted = false;
      leaving = false;
    }).then((f) => offs.push(f));
    on('ghost-sync', () => sync++).then((f) => offs.push(f));
    on('buddy-done', () => {
      granted = true;
      setTimeout(() => back(true), 1600);
    }).then((f) => offs.push(f));
    return () => offs.forEach((f) => f());
  });
</script>

<section class="panel" class:leaving>
  <button class="close" onclick={() => back(false)} title={t('guide.back')} aria-label={t('guide.back')}><Icon name="x" size={11} stroke={2.6} /></button>

  <div class="head" data-tauri-drag-region>
    {#key sync}<span class="icon" class:dragging class:lending={!granted && !dragging} role="button" tabindex="-1" title={t('perm.dragHint')} onpointerdown={grab}><Logo size={76} /></span>{/key}
    <h1 data-tauri-drag-region>{t('perm.title')}</h1>
  </div>

  {#if !granted}
    <p class="banner">{t('perm.banner')}</p>
  {/if}

  <div class="list">
    <div class="row">
      <span class="row-icon"><Icon name="wand" size={18} /></span>
      <span class="text">
        <b>{t('access.name')}</b>
        <span>{t('perm.accessAbout')}</span>
      </span>
      {#if granted}
        <span class="granted"><Icon name="circleCheck" size={14} stroke={2} />{t('access.granted')}</span>
      {:else}
        <button class="btn" onclick={() => api.axGuide().catch(() => {})}>{t('perm.grant')}</button>
      {/if}
    </div>
  </div>
</section>

<style>
  :global(html),
  :global(body),
  :global(#app) {
    background: transparent !important;
    overflow: hidden;
  }
  .panel {
    position: fixed;
    top: 0;
    left: 0;
    right: 0;
    display: flex;
    flex-direction: column;
    gap: var(--sp-4);
    padding: var(--sp-6) var(--sp-4) var(--sp-4);
    border-radius: var(--r-xl);
    background: var(--bg-panel);
    box-shadow: inset 0 0 0 1px var(--border-strong);
    animation: fade-in 220ms var(--ease-out) both;
  }
  .panel.leaving {
    animation: fade-out 200ms var(--ease) both;
  }
  @keyframes fade-out {
    to {
      opacity: 0;
    }
  }
  .close {
    position: absolute;
    top: 12px;
    left: 12px;
    display: grid;
    place-items: center;
    width: 20px;
    height: 20px;
    padding: 0;
    border: 0;
    border-radius: 50%;
    background: var(--bg-selected);
    color: var(--fg-2);
  }
  .close:hover {
    color: var(--fg);
  }
  .head {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--sp-3);
  }
  .icon {
    display: grid;
    cursor: grab;
    transition:
      filter var(--dur) var(--ease),
      opacity var(--dur) var(--ease);
  }
  .icon:active {
    cursor: grabbing;
  }
  .icon.lending {
    animation: lend 2.8s cubic-bezier(0.45, 0, 0.25, 1) infinite;
  }
  @keyframes lend {
    0%,
    5% {
      filter: none;
      opacity: 1;
    }
    12%,
    80% {
      filter: grayscale(1);
      opacity: 0.5;
    }
    95%,
    100% {
      filter: none;
      opacity: 1;
    }
  }
  .icon.dragging {
    filter: grayscale(1);
    opacity: 0.5;
  }
  h1 {
    font-size: var(--text-2xl);
    font-weight: var(--w-bold);
    letter-spacing: -0.01em;
  }
  .banner {
    padding: var(--sp-2) var(--sp-3);
    border-radius: var(--r-md);
    background: var(--bg-selected);
    font-size: var(--text-sm);
    font-weight: var(--w-semibold);
    line-height: 1.45;
    text-align: center;
    word-break: keep-all;
    text-wrap: balance;
  }
  .list {
    border-radius: var(--r-lg);
    box-shadow: inset 0 0 0 1px var(--border);
  }
  .row {
    display: flex;
    align-items: center;
    gap: var(--sp-3);
    padding: var(--sp-3);
  }
  .row-icon {
    flex: none;
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
    border-radius: var(--r-md);
    background: var(--bg-selected);
    color: var(--fg-2);
  }
  .text {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
    font-size: var(--text-sm);
    color: var(--fg-2);
    word-break: keep-all;
  }
  .text b {
    font-size: var(--text-md);
    color: var(--fg);
  }
  .granted {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    color: var(--ok);
    font-size: var(--text-sm);
    font-weight: var(--w-semibold);
    white-space: nowrap;
  }
</style>
