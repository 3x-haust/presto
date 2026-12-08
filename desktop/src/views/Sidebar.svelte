<script lang="ts">
  import Icon from '../components/Icon.svelte';
  import { KINDS } from '../lib/kinds';
  import { t, typeName } from '../lib/i18n';
  import { app, issueCount, lockNow, remember, type Filter, type Page } from '../lib/state.svelte';
  import { tip, until } from '../lib/util';

  let { mode = 'wide' }: { mode?: 'wide' | 'medium' | 'compact' } = $props();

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
  const locks = $derived(app.status?.locksAt ?? null);
  const issues = $derived.by(() => {
    void app.findings;
    return issueCount();
  });
  const clipLeft = $derived(app.clip ? Math.max(0, Math.min(app.clip.seconds, Math.ceil((app.clip.until - now) / 1000))) : 0);
</script>

{#snippet section(key: string, title: string)}
  <button class="section-title fold" onclick={() => fold(key)} aria-expanded={!app.folded.includes(key)}>
    <span>{title}</span>
    <span class="chev" class:shut={app.folded.includes(key)}><Icon name="chevronDown" size={11} stroke={2} /></span>
  </button>
{/snippet}

<nav class="sidebar">
  <div class="top drag">
    {#if mode === 'wide'}
      <button class="btn quiet icon" onclick={() => remember('sidebarHidden', true)} title={tip(t('nav.hideSidebar'), '⌃⌘S')} aria-label={t('nav.hideSidebar')}><Icon name="sidebar" /></button>
    {/if}
  </div>
  <div class="scroll">
    <button class="row" class:on={isItems && same(app.filter, { kind: 'all' })} onclick={() => pick({ kind: 'all' })}>
      <Icon name="grid" /><span>{t('nav.all')}</span><em>{app.items.length}</em>
    </button>
    <button class="row" class:on={isItems && same(app.filter, { kind: 'favorites' })} onclick={() => pick({ kind: 'favorites' })}>
      <Icon name="star" /><span>{t('nav.favorites')}</span><em>{counts.fav || ''}</em>
    </button>

    {#if counts.byType.size}
      {@render section('kinds', t('nav.categories'))}
      {#if !app.folded.includes('kinds')}
        <div class="rows">
          {#each KINDS.filter((k) => counts.byType.has(k.type)) as k}
            <button class="row" class:on={isItems && same(app.filter, { kind: 'type', type: k.type })} onclick={() => pick({ kind: 'type', type: k.type })}>
              <Icon name={k.icon} /><span>{typeName(k.type)}</span><em>{counts.byType.get(k.type)}</em>
            </button>
          {/each}
        </div>
      {/if}
    {/if}

    {#if counts.folders.length}
      {@render section('folders', t('nav.folders'))}
      {#if !app.folded.includes('folders')}
        <div class="rows">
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
        <div class="rows">
          {#each counts.tags as [name, n]}
            <button class="row" class:on={isItems && same(app.filter, { kind: 'tag', name })} onclick={() => pick({ kind: 'tag', name })}>
              <Icon name="tag" /><span>{name}</span><em>{n}</em>
            </button>
          {/each}
        </div>
      {/if}
    {/if}
  </div>

  <div class="bottom">
    {#if app.items.length}
      <button class="row check" class:on={app.page.kind === 'watchtower'} onclick={() => go({ kind: 'watchtower' })}>
        <Icon name={issues ? 'shieldAlert' : 'shieldCheck'} /><span>{t('nav.watchtower')}</span>
        {#if issues}<b class="count">{t('nav.issues', { n: issues })}</b>{:else}<em>{t('nav.allGood')}</em>{/if}
      </button>
    {/if}
    <div class="me">
      <span class="status" class:clip={clipLeft > 0} title={clipLeft > 0 ? t('copy.clears', { n: clipLeft }) : ''}>
        {#if clipLeft > 0}
          <Icon name="copy" size={12} />{t('nav.clipClears', { n: clipLeft })}
        {:else}
          {locks === 0 ? t('nav.noAutoLock') : locks ? t('nav.locksIn', { when: until(locks) }) : ''}
        {/if}
      </span>
      <button class="btn quiet icon" class:on={app.page.kind === 'activity'} onclick={() => go({ kind: 'activity' })} title={t('nav.activity')} aria-label={t('nav.activity')}><Icon name="clock" /></button>
      <button class="btn quiet icon" class:on={app.page.kind === 'settings'} onclick={() => go({ kind: 'settings' })} title={tip(t('nav.settings'), '⌘,')} aria-label={t('nav.settings')}><Icon name="gear" /></button>
      <button class="btn quiet icon" onclick={lockNow} title={tip(t('nav.lock'), '⌘L')} aria-label={t('nav.lock')}><Icon name="lock" /></button>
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
    display: flex;
    align-items: center;
    justify-content: flex-end;
    padding: 0 var(--sp-2);
  }
  .top :global(.btn) {
    -webkit-app-region: no-drag;
    color: var(--fg-3);
  }
  .top :global(.btn:hover) {
    color: var(--fg);
  }
  .scroll {
    flex: 1;
    overflow: auto;
    padding: 0 var(--sp-2) var(--sp-3);
  }
  .fold {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 4px;
    margin-top: var(--sp-3);
    padding: var(--sp-1) var(--sp-2);
    border: 0;
    border-radius: var(--r-sm);
    background: transparent;
    text-align: left;
  }
  .fold span:first-child {
    flex: 1;
  }
  .fold .chev {
    display: flex;
    opacity: 0;
    transition:
      opacity var(--dur-fast) var(--ease),
      transform var(--dur) var(--ease);
  }
  .fold:hover .chev,
  .fold:focus-visible .chev,
  .chev.shut {
    opacity: 1;
  }
  .chev.shut {
    transform: rotate(-90deg);
  }
  .fold:hover {
    color: var(--fg-2);
  }
  .rows {
    animation: fade-in var(--dur) var(--ease-out);
  }
  .row {
    width: 100%;
    height: var(--size-side-row);
    display: flex;
    align-items: center;
    gap: 7px;
    padding: 0 var(--sp-2);
    border: 0;
    border-radius: var(--r-md);
    background: transparent;
    color: var(--fg);
    font-size: var(--text-md);
    text-align: left;
    transition: background var(--dur-fast) var(--ease);
  }
  .row > :global(svg) {
    color: var(--fg-2);
  }
  .row:hover {
    background: var(--bg-hover);
  }
  .row.on {
    background: var(--bg-selected);
  }
  .row.on > :global(svg) {
    color: var(--accent-text);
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
    font-size: var(--text-xs);
    color: var(--fg-3);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
  .count {
    font-size: var(--text-xs);
    color: var(--fg-2);
    white-space: nowrap;
  }
  .check > :global(svg) {
    color: var(--fg-2);
  }
  .bottom {
    flex: none;
    padding: var(--sp-2);
    border-top: 1px solid var(--border);
  }
  .me {
    display: flex;
    align-items: center;
    gap: 0;
    margin-top: var(--sp-1);
    padding-left: var(--sp-2);
  }
  .me :global(.btn.icon) {
    color: var(--fg-3);
  }
  .me :global(.btn.icon:hover),
  .me :global(.btn.icon.on) {
    color: var(--fg);
  }
  .status {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 4px;
    font-size: var(--text-xs);
    color: var(--fg-3);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .status.clip {
    color: var(--accent-text);
    font-variant-numeric: tabular-nums;
  }
</style>
