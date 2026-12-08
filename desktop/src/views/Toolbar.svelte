<script lang="ts">
  import Icon from '../components/Icon.svelte';
  import NewItem from './sheets/NewItem.svelte';
  import { t } from '../lib/i18n';
  import { app, remember, visibleItems } from '../lib/state.svelte';
  import { mod, tip } from '../lib/util';

  let { mode, sideButton }: { mode: 'wide' | 'medium' | 'compact'; sideButton: boolean } = $props();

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

<div class="toolbar drag" class:compact={mode === 'compact'}>
  {#if sideButton}
    <button class="btn quiet icon side" onclick={nav} title={mode === 'wide' ? tip(t('nav.showSidebar'), '⌃⌘S') : t('nav.menu')} aria-label={mode === 'wide' ? t('nav.showSidebar') : t('nav.menu')}><Icon name="sidebar" /></button>
  {/if}
  <label class="search">
    <Icon name="search" size={15} />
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
      <button class="clear" onclick={() => (app.query = '')} aria-label={t('common.clear')} title={t('common.clear')}><Icon name="x" size={11} stroke={2.2} /></button>
    {:else}
      <span class="kbd">{mod}F</span>
    {/if}
  </label>
  <button
    class="btn primary new"
    class:icon={mode === 'compact'}
    class:open={app.sheet?.name === 'new-item'}
    bind:this={plusBtn}
    onclick={() => (app.sheet = app.sheet?.name === 'new-item' ? null : { name: 'new-item' })}
    title={tip(t('nav.newItem'), '⌘N')}
    aria-label={t('nav.newItem')}
    aria-haspopup="menu"
  >
    <Icon name="plus" size={15} stroke={2} />{#if mode !== 'compact'}<span>{t('nav.newItem')}</span>{/if}
  </button>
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
    padding: 0 var(--sp-4) 0 var(--sp-4);
    border-bottom: 1px solid var(--border);
    background: var(--bg);
  }
  :global(.inset.side-hidden) .toolbar,
  :global(.inset:not(.wide)) .toolbar {
    padding-left: 84px;
  }
  .toolbar :global(.btn),
  .search {
    -webkit-app-region: no-drag;
  }
  .side {
    color: var(--fg-2);
  }
  .search {
    flex: 1;
    min-width: 0;
    height: 30px;
    display: flex;
    align-items: center;
    gap: 7px;
    padding: 0 6px 0 10px;
    border-radius: var(--r-lg);
    background: var(--bg-field);
    box-shadow: inset 0 0 0 1px var(--border-strong);
    color: var(--fg-3);
    cursor: text;
    transition: box-shadow var(--dur-fast) var(--ease);
  }
  .search:focus-within {
    box-shadow:
      inset 0 0 0 1px var(--accent-press),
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
    color: var(--fg-3);
  }
  .search input::-webkit-search-cancel-button {
    display: none;
  }
  .search .kbd {
    background: transparent;
    letter-spacing: 0.04em;
  }
  .clear {
    width: 18px;
    height: 18px;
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
    height: 30px;
    gap: 5px;
    padding: 0 var(--sp-3) 0 10px;
  }
  .new.icon {
    width: 30px;
    padding: 0;
  }
  .new.open {
    background: var(--accent-press);
  }
</style>
