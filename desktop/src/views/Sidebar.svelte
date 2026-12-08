<script lang="ts">
  import Icon from '../components/Icon.svelte';
  import Logo from '../components/Logo.svelte';
  import Menu, { type MenuEntry } from '../components/Menu.svelte';
  import { t } from '../lib/i18n';
  import { app, issueCount, lockNow, remember, type Filter, type Page } from '../lib/state.svelte';
  import { kb, tip, until } from '../lib/util';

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

  let vaultBtn = $state<HTMLButtonElement>();
  let vaultOpen = $state(false);
  const vaultItems = $derived<MenuEntry[]>([
    { label: t('nav.settings'), icon: 'gear', kbd: kb('⌘,'), onselect: () => go({ kind: 'settings' }) },
    { label: t('plus.import'), icon: 'download', onselect: () => (app.sheet = { name: 'import' }) },
    { label: `${t('set.export')}…`, icon: 'upload', onselect: () => (app.sheet = { name: 'export' }) },
    'sep',
    { label: t('nav.lock'), icon: 'lock', kbd: kb('⌘L'), onselect: lockNow },
  ]);

  const isItems = $derived(app.page.kind === 'items');
  const locks = $derived(app.status?.locksAt ?? null);
  const issues = $derived.by(() => {
    void app.findings;
    return issueCount();
  });
  const clipLeft = $derived(app.clip ? Math.max(0, Math.min(app.clip.seconds, Math.ceil((app.clip.until - now) / 1000))) : 0);
</script>

{#snippet section(key: string, title: string)}
  <button class="fold" onclick={() => fold(key)} aria-expanded={!app.folded.includes(key)}>
    <span class="chev" class:shut={app.folded.includes(key)}><Icon name="chevronDown" size={11} stroke={2.2} /></span>
    <span>{title}</span>
  </button>
{/snippet}

<nav class="sidebar">
  <div class="top drag">
    {#if mode === 'wide'}
      <button class="btn quiet icon" onclick={() => remember('sidebarHidden', true)} title={tip(t('nav.hideSidebar'), '⌃⌘S')} aria-label={t('nav.hideSidebar')}><Icon name="sidebar" /></button>
    {/if}
  </div>

  <button class="vault" class:open={vaultOpen} bind:this={vaultBtn} onclick={() => (vaultOpen = !vaultOpen)} aria-haspopup="menu">
    <Logo size={26} />
    <span>{t('nav.vault')}</span>
    <Icon name="chevronDown" size={12} stroke={2} />
  </button>

  <div class="scroll">
    <div class="rows">
      <button class="row" class:on={isItems && same(app.filter, { kind: 'all' })} onclick={() => pick({ kind: 'all' })}>
        <Icon name="grid" /><span>{t('nav.all')}</span><em>{app.items.length}</em>
      </button>
      <button class="row" class:on={isItems && same(app.filter, { kind: 'favorites' })} onclick={() => pick({ kind: 'favorites' })}>
        <Icon name="star" /><span>{t('nav.favorites')}</span><em>{counts.fav || ''}</em>
      </button>
      {#if app.items.length}
        <button class="row" class:on={app.page.kind === 'watchtower'} onclick={() => go({ kind: 'watchtower' })}>
          <Icon name={issues ? 'shieldAlert' : 'shieldCheck'} /><span>{t('nav.watchtower')}</span>
          {#if issues}<b class="badge">{issues}</b>{/if}
        </button>
      {/if}
    </div>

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
    <button class="row" class:on={app.page.kind === 'generator'} onclick={() => go({ kind: 'generator' })}>
      <Icon name="wand" /><span>{t('gen.title')}</span>
    </button>
    <button class="row" class:on={app.page.kind === 'activity'} onclick={() => go({ kind: 'activity' })}>
      <Icon name="clock" /><span>{t('nav.activity')}</span>
    </button>
    <div class="me">
      <span class="status" class:clip={clipLeft > 0} title={clipLeft > 0 ? t('copy.clears', { n: clipLeft }) : ''}>
        {#if clipLeft > 0}
          <Icon name="copy" size={12} />{t('nav.clipClears', { n: clipLeft })}
        {:else}
          {locks === 0 ? t('nav.noAutoLock') : locks ? t('nav.locksIn', { when: until(locks) }) : ''}
        {/if}
      </span>
      <button class="btn quiet icon" class:on={app.page.kind === 'settings'} onclick={() => go({ kind: 'settings' })} title={tip(t('nav.settings'), '⌘,')} aria-label={t('nav.settings')}><Icon name="gear" /></button>
      <button class="btn quiet icon" onclick={lockNow} title={tip(t('nav.lock'), '⌘L')} aria-label={t('nav.lock')}><Icon name="lock" /></button>
    </div>
  </div>
</nav>

{#if vaultOpen && vaultBtn}
  <Menu anchor={vaultBtn} items={vaultItems} width={204} onclose={() => (vaultOpen = false)} />
{/if}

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
  .vault {
    flex: none;
    display: flex;
    align-items: center;
    gap: 9px;
    margin: 0 var(--sp-2) var(--sp-2);
    height: 40px;
    padding: 0 10px 0 7px;
    border: 0;
    border-radius: var(--r-lg);
    background: transparent;
    color: var(--fg);
    font-size: var(--text-lg);
    font-weight: var(--w-semibold);
    text-align: left;
  }
  .vault span {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .vault > :global(svg:last-child) {
    color: var(--fg-3);
  }
  .vault:hover,
  .vault.open {
    background: var(--bg-hover);
  }
  .scroll {
    flex: 1;
    overflow: auto;
    padding: var(--sp-1) var(--sp-2) var(--sp-3);
    border-top: 1px solid var(--border);
  }
  .rows {
    display: flex;
    flex-direction: column;
    gap: 1px;
  }
  .fold {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 5px;
    margin-top: var(--sp-4);
    margin-bottom: 2px;
    padding: 2px var(--sp-2);
    border: 0;
    border-radius: var(--r-sm);
    background: transparent;
    color: var(--fg-3);
    font-size: var(--text-xs);
    font-weight: var(--w-semibold);
    letter-spacing: var(--tracking-caps);
    text-transform: uppercase;
    text-align: left;
  }
  .fold:hover {
    color: var(--fg-2);
  }
  .chev {
    display: flex;
    transition: transform var(--dur) var(--ease);
  }
  .chev.shut {
    transform: rotate(-90deg);
  }
  .row {
    width: 100%;
    height: var(--size-side-row);
    display: flex;
    align-items: center;
    gap: 8px;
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
    color: var(--fg);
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
  .badge {
    min-width: 18px;
    height: 16px;
    padding: 0 5px;
    border-radius: var(--r-full);
    background: var(--danger-soft);
    color: var(--danger);
    font-size: var(--text-2xs);
    font-weight: var(--w-semibold);
    line-height: 16px;
    text-align: center;
    font-variant-numeric: tabular-nums;
  }
  .bottom {
    flex: none;
    display: flex;
    flex-direction: column;
    gap: 1px;
    padding: var(--sp-2);
    border-top: 1px solid var(--border);
  }
  .me {
    display: flex;
    align-items: center;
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
