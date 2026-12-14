<script lang="ts">
  import Icon from '../components/Icon.svelte';
  import NewItem from './sheets/NewItem.svelte';
  import { t } from '../lib/i18n';
  import { app, closeSettings, remember, visibleItems } from '../lib/state.svelte';
  import { tip } from '../lib/util';

  let { mode, sideButton, back = false, bare = false }: { mode: 'wide' | 'medium' | 'compact'; sideButton: boolean; back?: boolean; bare?: boolean } = $props();

  let plusBtn = $state<HTMLButtonElement>();

  function nav() {
    if (mode === 'wide') remember('sidebarHidden', false);
    else app.compactPane = app.compactPane === 'nav' ? 'list' : 'nav';
  }

  function toItems() {
    if (app.page.kind !== 'items') {
      app.page = { kind: 'items' };
      app.editing = null;
    }
    if (mode === 'compact' && app.compactPane !== 'list') app.compactPane = 'list';
  }

  function select(id: string) {
    app.selected = id;
    app.editing = null;
    if (mode === 'compact') app.compactPane = 'detail';
  }

  function keys(e: KeyboardEvent) {
    const input = e.target as HTMLInputElement;
    const list = visibleItems();
    if (e.key === 'Escape') {
      app.query = '';
      input.blur();
    } else if (e.key === 'ArrowDown' && list.length) {
      e.preventDefault();
      input.blur();
      select(list[0].id);
      document.querySelector(`[data-item="${list[0].id}"]`)?.scrollIntoView({ block: 'nearest' });
    } else if (e.key === 'Enter' && list.length) {
      select(list[0].id);
    }
  }
</script>

<div class="toolbar drag" class:bare data-tauri-drag-region>
  {#if sideButton}
    <button class="btn quiet icon side" onclick={nav} title={mode === 'wide' ? tip(t('nav.showSidebar'), '⌃⌘S') : t('nav.menu')} aria-label={mode === 'wide' ? t('nav.showSidebar') : t('nav.menu')}><Icon name="sidebar" /></button>
  {/if}
  {#if back}
    <button class="btn quiet back" onclick={closeSettings} title={tip(t('common.back'), 'Esc')}><Icon name="chevronLeft" /><span>{t('common.back')}</span></button>
  {/if}
  {#if !bare}
    <label class="search">
      <Icon name="search" size={14} />
      <input
        id="search"
        type="search"
        placeholder={t('list.search')}
        bind:value={app.query}
        oninput={toItems}
        onfocus={toItems}
        autocomplete="off"
        spellcheck="false"
        onkeydown={keys}
      />
      {#if app.query}
        <button class="clear" onclick={() => (app.query = '')} aria-label={t('common.clear')} title={t('common.clear')}><Icon name="x" size={10} stroke={2.4} /></button>
      {/if}
    </label>
    <button
      class="btn icon new"
      class:open={app.sheet?.name === 'new-item'}
      bind:this={plusBtn}
      onclick={() => (app.sheet = app.sheet?.name === 'new-item' ? null : { name: 'new-item' })}
      title={tip(t('nav.newItem'), '⌘N')}
      aria-label={t('nav.newItem')}
      aria-haspopup="menu"
    >
      <Icon name="plus" size={16} stroke={2} />
    </button>
  {/if}
</div>

{#if app.sheet?.name === 'new-item' && plusBtn}
  <NewItem anchor={plusBtn} onclose={() => (app.sheet = null)} />
{/if}

<style>
  .toolbar {
    flex: none;
    height: var(--h-titlebar);
    display: flex;
    align-items: center;
    gap: var(--sp-2);
    padding: 0 var(--sp-3);
    transition: padding var(--dur-slow) var(--ease-out);
  }
  :global(.inset.side-hidden) .toolbar,
  :global(.inset:not(.wide)) .toolbar {
    padding-left: 80px;
  }
  .toolbar :global(.btn),
  .search {
    -webkit-app-region: no-drag;
  }
  .side {
    color: var(--fg-2);
    animation: fade-in var(--dur-slow) var(--ease-out);
  }
  .back {
    gap: 2px;
    padding-left: 4px;
    font-weight: var(--w-semibold);
    animation: fade-in var(--dur-slow) var(--ease-out);
  }
  .back :global(svg) {
    color: var(--fg-icon);
  }
  .search {
    flex: 1;
    min-width: 0;
    height: 32px;
    display: flex;
    align-items: center;
    gap: 7px;
    padding: 0 8px 0 12px;
    border-radius: var(--r-full);
    background: var(--bg-sunken);
    color: var(--fg-2);
    cursor: text;
    transition: box-shadow var(--dur-fast) var(--ease);
  }
  .search:focus-within {
    background: var(--bg-field);
    box-shadow:
      inset 0 0 0 1px var(--focus-line),
      var(--focus-ring);
  }
  .search input {
    flex: 1;
    min-width: 0;
    height: 100%;
    border: 0;
    outline: 0;
    background: transparent;
    font-size: var(--text-md);
    color: var(--fg);
  }
  .search input::placeholder {
    color: var(--fg-2);
  }
  .search input::-webkit-search-cancel-button {
    display: none;
  }
  .clear {
    width: 16px;
    height: 16px;
    display: grid;
    place-items: center;
    padding: 0;
    border: 0;
    border-radius: var(--r-full);
    background: var(--fg-3);
    color: var(--bg);
  }
  .clear:hover {
    background: var(--fg-2);
  }
  .new {
    width: 32px;
    height: 32px;
    border-radius: var(--r-lg);
    background: var(--bg-sunken);
    box-shadow: none;
    color: var(--fg);
  }
  .new:hover,
  .new.open {
    background: var(--bg-press);
  }
</style>
