<script lang="ts">
  import Icon from '../components/Icon.svelte';
  import ItemIcon from '../components/ItemIcon.svelte';
  import Empty from '../components/Empty.svelte';
  import { t, typeName } from '../lib/i18n';
  import Menu, { type MenuEntry } from '../components/Menu.svelte';
  import { app, remember, startOpen, visibleItems } from '../lib/state.svelte';
  import { kb, mod, tip } from '../lib/util';

  let { mode }: { mode: 'wide' | 'medium' | 'compact' } = $props();

  const list = $derived.by(() => {
    void app.revision;
    void app.query;
    void app.filter;
    void app.sort;
    return visibleItems();
  });

  const heading = $derived.by(() => {
    const f = app.filter;
    if (f.kind === 'favorites') return t('nav.favorites');
    if (f.kind === 'type') return typeName(f.type);
    if (f.kind === 'folder' || f.kind === 'tag') return f.name;
    return t('nav.all');
  });

  let plusBtn = $state<HTMLButtonElement>();
  let plusOpen = $state(false);
  const sideButton = $derived(mode !== 'wide' || app.sidebarHidden);

  const plusItems = $derived<MenuEntry[]>([
    { label: t('plus.login'), icon: 'key', onselect: () => newItem('login') },
    { label: t('plus.other'), icon: 'plus', kbd: kb('⌘N'), onselect: () => (app.sheet = { name: 'new-item' }) },
    'sep',
    { label: t('plus.generate'), icon: 'wand', onselect: () => (app.page = { kind: 'generator' }) },
    { label: t('plus.import'), icon: 'download', onselect: () => (app.sheet = { name: 'import' }) },
  ]);

  function newItem(type: string) {
    app.page = { kind: 'items' };
    app.editing = { id: null, type };
    app.compactPane = 'detail';
  }

  function nav() {
    if (mode === 'wide') remember('sidebarHidden', false);
    else app.compactPane = 'nav';
  }

  function select(id: string) {
    app.selected = id;
    app.editing = null;
    if (mode === 'compact') app.compactPane = 'detail';
  }
</script>

<section class="list">
  <header class="drag">
    {#if sideButton}
      <button class="btn quiet icon" onclick={nav} title={mode === 'wide' ? tip(t('nav.showSidebar'), '⌃⌘S') : t('nav.menu')} aria-label={mode === 'wide' ? t('nav.showSidebar') : t('nav.menu')}><Icon name="sidebar" /></button>
    {/if}
    <div class="search">
      <Icon name="search" size={14} />
      <input
        id="search"
        type="search"
        placeholder={t('list.search')}
        bind:value={app.query}
        autocomplete="off"
        spellcheck="false"
        onkeydown={(e) => {
          if (e.key === 'Escape') {
            app.query = '';
            (e.target as HTMLInputElement).blur();
          } else if (e.key === 'ArrowDown' && list.length) {
            e.preventDefault();
            (e.target as HTMLInputElement).blur();
            select(list[0].id);
          } else if (e.key === 'Enter' && list.length) {
            select(list[0].id);
          }
        }}
      />
      {#if !app.query}<span class="kbd">{mod}F</span>{/if}
    </div>
    <button class="btn primary icon" bind:this={plusBtn} onclick={() => (plusOpen = !plusOpen)} title={tip(t('nav.newItem'), '⌘N')} aria-label={t('nav.newItem')} aria-haspopup="menu"><Icon name="plus" stroke={2} /></button>
  </header>

  <div class="sub">
    <h2>{heading}</h2>
    <button class="sort" onclick={() => (app.sort = app.sort === 'name' ? 'recent' : 'name')}>
      {app.sort === 'name' ? t('list.sortName') : t('list.sortRecent')}<Icon name="chevronDown" size={12} />
    </button>
  </div>

  <div class="rows" role="listbox" aria-label={heading}>
    {#if app.items.length === 0}
      <Empty icon="key" title={t('list.emptyTitle')} body={t('list.emptyBody')}>
        {#if !startOpen()}
          <button class="btn primary" onclick={() => (app.sheet = { name: 'import' })}><Icon name="download" />{t('set.import')}</button>
        {/if}
        <button class="btn" onclick={() => (app.sheet = { name: 'new-item' })}><Icon name="plus" />{t('nav.newItem')}</button>
      </Empty>
    {:else if list.length === 0}
      {#if app.query}
        <Empty icon="search" tone="muted" title={t('list.noResultsTitle')} body={t('list.noResultsBody')} />
      {:else}
        <Empty icon={app.filter.kind === 'favorites' ? 'star' : 'folder'} tone="muted" title={t('list.noneInFilter')} />
      {/if}
    {:else}
      {#each list as item (item.id)}
        <button
          class="row"
          class:on={app.selected === item.id}
          data-item={item.id}
          role="option"
          aria-selected={app.selected === item.id}
          onclick={() => select(item.id)}
        >
          <ItemIcon type={item.type} title={item.title} sites={item.sites} size={28} />
          <span class="text">
            <span class="title">{item.title}</span>
            <span class="subtitle">{item.subtitle || typeName(item.type)}</span>
          </span>
          {#if item.favorite}<span class="fav"><Icon name="starFill" size={11} /></span>{/if}
        </button>
      {/each}
    {/if}
    {#if app.unreadable}<p class="unreadable"><Icon name="alert" size={14} />{t('list.unreadable', { n: app.unreadable })}</p>{/if}
  </div>
  <footer class="faint">{list.length === 1 ? t('list.count1') : t('list.count', { n: list.length })}</footer>
</section>

{#if plusOpen && plusBtn}
  <Menu anchor={plusBtn} items={plusItems} align="end" onclose={() => (plusOpen = false)} />
{/if}

<style>
  .list {
    min-width: 0;
    height: 100%;
    display: flex;
    flex-direction: column;
    background: var(--bg-list);
    border-right: 1px solid var(--border);
  }
  header {
    flex: none;
    height: var(--h-titlebar);
    display: flex;
    align-items: center;
    gap: var(--sp-2);
    padding: 0 var(--sp-3);
  }
  :global(.inset:not(.wide)) header,
  :global(.inset.side-hidden) header {
    padding-left: 84px;
  }
  .search {
    flex: 1;
    min-width: 0;
    height: 28px;
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 0 var(--sp-2);
    border-radius: var(--r-md);
    background: var(--bg-sunken);
    color: var(--fg-3);
    -webkit-app-region: no-drag;
    transition: box-shadow var(--dur-fast) var(--ease);
  }
  .search:focus-within {
    box-shadow: var(--focus-ring);
  }
  .search input {
    flex: 1;
    min-width: 0;
    border: 0;
    outline: 0;
    background: transparent;
    font-size: var(--text-md);
    color: var(--fg);
  }
  .search input::placeholder {
    color: var(--fg-3);
  }
  .search input::-webkit-search-cancel-button {
    display: none;
  }
  .search .kbd {
    background: transparent;
  }
  header :global(.btn) {
    -webkit-app-region: no-drag;
  }
  header :global(.btn.primary.icon) {
    width: 28px;
    height: 28px;
  }
  .sub {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    padding: var(--sp-1) var(--sp-4) var(--sp-2);
  }
  h2 {
    font-size: var(--text-md);
    font-weight: var(--w-semibold);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .sort {
    display: flex;
    align-items: center;
    gap: 2px;
    border: 0;
    padding: 0;
    background: transparent;
    color: var(--fg-2);
    font-size: var(--text-xs);
    white-space: nowrap;
  }
  .sort:hover {
    color: var(--fg);
  }
  .rows {
    flex: 1;
    overflow: auto;
    padding: 0 var(--sp-2) var(--sp-2);
  }
  .row {
    width: 100%;
    height: var(--size-row);
    transition: background var(--dur-fast) var(--ease);
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0 var(--sp-2);
    border: 0;
    border-radius: var(--r-md);
    background: transparent;
    text-align: left;
  }
  .row:hover {
    background: var(--bg-hover);
  }
  .row.on {
    background: var(--row-selected);
  }
  .text {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    line-height: 1.3;
  }
  .title,
  .subtitle {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .title {
    font-size: var(--text-md);
    font-weight: var(--w-medium);
    color: var(--fg);
  }
  .subtitle {
    font-size: var(--text-xs);
    color: var(--fg-2);
  }
  .fav {
    color: var(--fg-3);
  }
  .unreadable {
    display: flex;
    align-items: center;
    gap: var(--sp-1);
    padding: var(--sp-2);
    font-size: var(--text-sm);
    color: var(--warn);
  }
  footer {
    flex: none;
    padding: 6px var(--sp-4);
    font-size: var(--text-xs);
    border-top: 1px solid var(--border);
  }
</style>
