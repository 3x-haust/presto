<script lang="ts">
  import Icon from '../components/Icon.svelte';
  import Logo from '../components/Logo.svelte';
  import { KINDS } from '../lib/kinds';
  import { t, typeName } from '../lib/i18n';
  import { app, lockNow, type Filter, type Page } from '../lib/state.svelte';
  import { until } from '../lib/util';

  const counts = $derived.by(() => {
    const byType = new Map<string, number>();
    const folders = new Map<string, number>();
    const tags = new Map<string, number>();
    let fav = 0;
    for (const i of app.items) {
      byType.set(i.type, (byType.get(i.type) ?? 0) + 1);
      if (i.folder) folders.set(i.folder, (folders.get(i.folder) ?? 0) + 1);
      for (const tg of i.tags) tags.set(tg, (tags.get(tg) ?? 0) + 1);
      if (i.favorite) fav++;
    }
    return {
      byType,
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

  const isItems = $derived(app.page.kind === 'items');
  const locks = $derived(app.status?.locksAt ?? null);
</script>

<nav class="sidebar">
  <div class="top drag"></div>
  <div class="scroll">
    <button class="row" class:on={isItems && same(app.filter, { kind: 'all' })} onclick={() => pick({ kind: 'all' })}>
      <Icon name="grid" /><span>{t('nav.all')}</span><em>{app.items.length}</em>
    </button>
    <button class="row" class:on={isItems && same(app.filter, { kind: 'favorites' })} onclick={() => pick({ kind: 'favorites' })}>
      <Icon name="star" /><span>{t('nav.favorites')}</span><em>{counts.fav || ''}</em>
    </button>

    {#if counts.byType.size}
      <p class="section-title">{t('nav.categories')}</p>
      {#each KINDS.filter((k) => counts.byType.has(k.type)) as k}
        <button class="row" class:on={isItems && same(app.filter, { kind: 'type', type: k.type })} onclick={() => pick({ kind: 'type', type: k.type })}>
          <span class="glyph" style="color:{k.hue}"><Icon name={k.icon} /></span><span>{typeName(k.type)}</span><em>{counts.byType.get(k.type)}</em>
        </button>
      {/each}
    {/if}

    {#if counts.folders.length}
      <p class="section-title">{t('nav.folders')}</p>
      {#each counts.folders as [name, n]}
        <button class="row" class:on={isItems && same(app.filter, { kind: 'folder', name })} onclick={() => pick({ kind: 'folder', name })}>
          <Icon name="folder" /><span>{name}</span><em>{n}</em>
        </button>
      {/each}
    {/if}

    {#if counts.tags.length}
      <p class="section-title">{t('nav.tags')}</p>
      {#each counts.tags as [name, n]}
        <button class="row" class:on={isItems && same(app.filter, { kind: 'tag', name })} onclick={() => pick({ kind: 'tag', name })}>
          <Icon name="tag" /><span>{name}</span><em>{n}</em>
        </button>
      {/each}
    {/if}
  </div>

  <div class="bottom">
    <button class="row" class:on={app.page.kind === 'watchtower'} onclick={() => go({ kind: 'watchtower' })}>
      <Icon name="shieldCheck" /><span>{t('nav.watchtower')}</span>
    </button>
    <button class="row" class:on={app.page.kind === 'generator'} onclick={() => go({ kind: 'generator' })}>
      <Icon name="wand" /><span>{t('nav.generator')}</span>
    </button>
    <button class="row" class:on={app.page.kind === 'activity'} onclick={() => go({ kind: 'activity' })}>
      <Icon name="clock" /><span>{t('nav.activity')}</span>
    </button>
    <button class="row" class:on={app.page.kind === 'settings'} onclick={() => go({ kind: 'settings' })}>
      <Icon name="sliders" /><span>{t('nav.settings')}</span>
    </button>
    <div class="me">
      <Logo size={22} />
      <div class="who">
        <b>Presto</b>
        <span class="faint">{locks === 0 ? t('nav.noAutoLock') : locks ? t('nav.locksIn', { when: until(locks) }) : ''}</span>
      </div>
      <button class="btn quiet icon" onclick={lockNow} title={t('nav.lock')} aria-label={t('nav.lock')}><Icon name="lock" /></button>
    </div>
  </div>
</nav>

<style>
  .sidebar {
    height: 100%;
    min-width: 0;
    display: flex;
    flex-direction: column;
    background: var(--bg-sidebar);
    border-right: 1px solid var(--border);
  }
  .top {
    flex: none;
    height: var(--h-titlebar);
  }
  .scroll {
    flex: 1;
    overflow: auto;
    padding: 0 var(--sp-2) var(--sp-3);
  }
  .section-title {
    padding: var(--sp-4) var(--sp-2) var(--sp-1);
  }
  .row {
    width: 100%;
    height: 30px;
    display: flex;
    align-items: center;
    gap: var(--sp-2);
    padding: 0 var(--sp-2);
    border: 0;
    border-radius: var(--r-md);
    background: transparent;
    color: var(--fg-2);
    font-size: var(--text-md);
    text-align: left;
    transition:
      background var(--dur-fast) var(--ease),
      color var(--dur-fast) var(--ease);
  }
  .row:hover {
    background: var(--bg-hover);
    color: var(--fg);
  }
  .row.on {
    background: var(--bg-selected);
    color: var(--fg);
    font-weight: var(--w-medium);
  }
  .row.on > :global(svg) {
    color: var(--accent-text);
  }
  .row span:not(.glyph) {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .glyph {
    display: flex;
  }
  em {
    font-style: normal;
    font-size: var(--text-xs);
    color: var(--fg-3);
    font-variant-numeric: tabular-nums;
  }
  .bottom {
    flex: none;
    padding: var(--sp-2);
    border-top: 1px solid var(--border);
  }
  .me {
    display: flex;
    align-items: center;
    gap: var(--sp-2);
    margin-top: var(--sp-2);
    padding: var(--sp-1) var(--sp-1) 0 var(--sp-2);
  }
  .who {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    line-height: 1.2;
  }
  .who b {
    font-size: var(--text-sm);
    font-weight: var(--w-semibold);
  }
  .who span {
    font-size: var(--text-xs);
  }
</style>
