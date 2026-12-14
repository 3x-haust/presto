<script lang="ts">
  import Icon from '../components/Icon.svelte';
  import { t } from '../lib/i18n';
  import { phone } from '../lib/platform';
  import { app, closeSettings, issueCount, lockNow, openSettings, remember, type Filter, type Page } from '../lib/state.svelte';
  import { tip, until } from '../lib/util';
  import { SECTIONS } from '../lib/sections';
  import type { Key } from '../lib/i18n';

  let { mode = 'wide' }: { mode?: 'wide' | 'medium' | 'compact' } = $props();

  const counts = $derived.by(() => {
    const folders = new Map<string, number>();
    const tags = new Map<string, number>();
    let fav = 0;
    for (const i of app.items) {
      if (i.folder) folders.set(i.folder, (folders.get(i.folder) ?? 0) + 1);
      for (const tg of i.tags) tags.set(tg, (tags.get(tg) ?? 0) + 1);
      if (i.favorite) fav++;
    }
    return {
      fav,
      folders: [...folders].sort((a, b) => a[0].localeCompare(b[0])),
      tags: [...tags].sort((a, b) => a[0].localeCompare(b[0])),
    };
  });

  function same(a: Filter, b: Filter) {
    return JSON.stringify(a) === JSON.stringify(b);
  }

  function pick(f: Filter) {
    app.filter = f;
    app.page = { kind: 'items' };
    app.editing = null;
    app.compactPane = 'list';
  }

  function go(p: Page) {
    app.page = p;
    app.editing = null;
    app.compactPane = 'list';
  }

  function fold(key: string) {
    const f = app.folded.includes(key) ? app.folded.filter((x) => x !== key) : [...app.folded, key];
    remember('folded', f);
  }

  let now = $state(Date.now());
  $effect(() => {
    if (!app.clip) return;
    now = Date.now();
    const timer = setInterval(() => {
      now = Date.now();
      if (app.clip && now >= app.clip.until) app.clip = null;
    }, 1000);
    return () => clearInterval(timer);
  });

  const isItems = $derived(app.page.kind === 'items');
  const inSettings = $derived(mode === 'wide' && app.page.kind === 'settings');
  const setSection = $derived(app.page.kind === 'settings' ? (app.page.section ?? 'general') : null);

  function gear() {
    if (app.page.kind === 'settings') closeSettings();
    else openSettings();
    app.compactPane = 'list';
  }
  const locks = $derived(app.status?.locksAt ?? null);
  const issues = $derived.by(() => {
    void app.findings;
    return issueCount();
  });
  const clipLeft = $derived(app.clip ? Math.max(0, Math.min(app.clip.seconds, Math.ceil((app.clip.until - now) / 1000))) : 0);
</script>

{#snippet section(key: string, title: string)}
  <button class="fold" onclick={() => fold(key)} aria-expanded={!app.folded.includes(key)}>
    <span>{title}</span>
    <span class="chev" class:shut={app.folded.includes(key)}><Icon name="chevronDown" size={10} stroke={2.4} /></span>
  </button>
{/snippet}

<nav class="sidebar">
  <div class="top drag" data-tauri-drag-region>
    {#if mode === 'wide'}
      <button class="btn quiet icon" onclick={() => remember('sidebarHidden', true)} title={tip(t('nav.hideSidebar'), '⌃⌘S')} aria-label={t('nav.hideSidebar')}><Icon name="sidebar" /></button>
    {/if}
  </div>

  <div class="track" class:settings={inSettings}>
  <div class="scroll" inert={inSettings}>
    <div class="rows">
      <button class="row" class:on={isItems && same(app.filter, { kind: 'all' })} onclick={() => pick({ kind: 'all' })}>
        <Icon name="grid" /><span>{t('nav.all')}</span><em>{app.items.length}</em>
      </button>
      <button class="row" class:on={isItems && same(app.filter, { kind: 'favorites' })} onclick={() => pick({ kind: 'favorites' })}>
        <Icon name="star" /><span>{t('nav.favorites')}</span><em>{counts.fav || ''}</em>
      </button>
      <button class="row" class:on={isItems && same(app.filter, { kind: 'deleted' })} onclick={() => pick({ kind: 'deleted' })}>
        <Icon name="trash" /><span>{t('trash.title')}</span><em>{app.trash.length || ''}</em>
      </button>
    </div>

    <div class="rows">
      {#if app.items.length}
        <button class="row" class:on={app.page.kind === 'watchtower'} onclick={() => go({ kind: 'watchtower' })}>
          <Icon name="shieldCheck" /><span>{t('nav.watchtower')}</span><em>{issues || ''}</em>
        </button>
      {/if}
      <button class="row" class:on={app.page.kind === 'generator'} onclick={() => go({ kind: 'generator' })}>
        <Icon name="wand" /><span>{t('gen.title')}</span>
      </button>
      {#if !phone}
      <button class="row" class:on={app.page.kind === 'activity'} onclick={() => go({ kind: 'activity' })}>
        <Icon name="clock" /><span>{t('nav.activity')}</span>
      </button>
      {/if}
    </div>

    {#if counts.folders.length}
      {@render section('folders', t('nav.folders'))}
      {#if !app.folded.includes('folders')}
        <div class="rows tight">
          {#each counts.folders as [name, n]}
            <button class="row" class:on={isItems && same(app.filter, { kind: 'folder', name })} onclick={() => pick({ kind: 'folder', name })}>
              <Icon name="folder" /><span>{name}</span><em>{n}</em>
            </button>
          {/each}
        </div>
      {/if}
    {/if}

    {#if counts.tags.length}
      {@render section('tags', t('nav.tags'))}
      {#if !app.folded.includes('tags')}
        <div class="rows tight">
          {#each counts.tags as [name, n]}
            <button class="row" class:on={isItems && same(app.filter, { kind: 'tag', name })} onclick={() => pick({ kind: 'tag', name })}>
              <Icon name="tag" /><span>{name}</span><em>{n}</em>
            </button>
          {/each}
        </div>
      {/if}
    {/if}
  </div>

  <div class="scroll" inert={!inSettings} aria-label={t('set.title')}>
    <div class="rows">
      <button class="row back" onclick={closeSettings}>
        <Icon name="chevronLeft" /><span>{t('common.back')}</span>
      </button>
    </div>
    <div class="rows">
      {#each SECTIONS as [id, icon]}
        <button class="row" class:on={setSection === id} aria-current={setSection === id ? 'page' : undefined} onclick={() => openSettings(id)}>
          <Icon name={icon} /><span>{t(`set.${id}` as Key)}</span>
        </button>
      {/each}
    </div>
  </div>
  </div>

  <div class="bottom">
    <span class="status" title={clipLeft > 0 ? t('copy.clears', { n: clipLeft }) : ''}>
      {#if clipLeft > 0}
        {t('nav.clipClears', { n: clipLeft })}
      {:else}
        {locks === 0 ? t('nav.noAutoLock') : locks ? t('nav.locksIn', { when: until(locks) }) : ''}
      {/if}
    </span>
    <button class="btn quiet icon" class:on={app.page.kind === 'settings'} onclick={gear} title={tip(t('nav.settings'), '⌘,')} aria-label={t('nav.settings')}><Icon name="gear" /></button>
    <button class="btn quiet icon" onclick={lockNow} title={tip(t('nav.lock'), '⌘L')} aria-label={t('nav.lock')}><Icon name="lock" /></button>
  </div>
</nav>

<style>
  .sidebar {
    height: 100%;
    min-width: 0;
    overflow: hidden;
    display: flex;
    flex-direction: column;
    background: transparent;
  }
  .top {
    flex: none;
    height: calc(var(--h-titlebar) + var(--gap));
    display: flex;
    align-items: center;
    justify-content: flex-end;
    padding: var(--gap) var(--sp-2) 0;
  }
  .top :global(.btn) {
    -webkit-app-region: no-drag;
  }
  .track {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: 100% 100%;
    transition: transform var(--dur-slow) var(--ease-out);
  }
  .track.settings {
    transform: translateX(-100%);
  }
  .scroll {
    min-width: 0;
    overflow: auto;
    padding: 0 var(--sp-2) var(--sp-3);
    transition: opacity var(--dur-slow) var(--ease-out);
  }
  .scroll[inert] {
    opacity: 0;
  }
  .back {
    color: var(--fg-2);
  }
  .rows {
    display: flex;
    flex-direction: column;
    gap: 1px;
  }
  .rows + .rows {
    margin-top: var(--sp-3);
  }
  .fold {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 4px;
    margin-top: var(--sp-4);
    padding: 0 var(--sp-2);
    height: 24px;
    border: 0;
    background: transparent;
    color: var(--fg-3);
    font-size: var(--text-xs);
    font-weight: var(--w-semibold);
    text-align: left;
  }
  .fold span:first-child {
    flex: 1;
  }
  .chev {
    display: flex;
    opacity: 0;
    transition:
      transform var(--dur) var(--ease),
      opacity var(--dur-fast) var(--ease);
  }
  .fold:hover .chev,
  .chev.shut {
    opacity: 1;
  }
  .chev.shut {
    transform: rotate(-90deg);
  }
  .fold:hover {
    color: var(--fg-2);
  }
  .row {
    width: 100%;
    height: var(--size-side-row);
    display: flex;
    align-items: center;
    gap: var(--sp-2);
    padding: 0 var(--sp-2);
    border: 0;
    border-radius: var(--r-md);
    background: transparent;
    color: var(--fg);
    font-size: var(--text-md);
    text-align: left;
  }
  .row > :global(svg) {
    color: var(--fg-icon);
    transition: color var(--dur-fast) var(--ease);
  }
  .row:hover {
    background: var(--bg-hover);
  }
  .row.on {
    background: var(--bg-selected);
    font-weight: var(--w-medium);
  }
  .row.on > :global(svg) {
    color: var(--brand-ink);
  }
  .row span {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  em {
    font-style: normal;
    font-size: var(--text-sm);
    color: var(--fg-3);
    font-variant-numeric: tabular-nums;
  }
  .bottom {
    flex: none;
    height: 44px;
    display: flex;
    align-items: center;
    gap: 2px;
    padding: 0 var(--sp-2) var(--sp-1) var(--sp-4);
  }
  .bottom :global(.btn.on) {
    color: var(--fg);
    background: var(--bg-selected);
  }
  .status {
    flex: 1;
    min-width: 0;
    font-size: var(--text-sm);
    color: var(--fg-2);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }
</style>
