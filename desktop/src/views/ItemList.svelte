<script lang="ts">
  import Icon from '../components/Icon.svelte';
  import ItemIcon from '../components/ItemIcon.svelte';
  import Empty from '../components/Empty.svelte';
  import Bunny from '../components/Bunny.svelte';
  import Menu, { type MenuEntry } from '../components/Menu.svelte';
  import { KINDS } from '../lib/kinds';
  import { t, typeName } from '../lib/i18n';
  import { app, copyField, groupedItems, refreshItems, restoreItems, toastError, trashItems, visibleItems } from '../lib/state.svelte';
  import { api } from '../lib/api';
  import { popup } from '../lib/context';
  import type { Overview } from '../lib/types';

  let { mode }: { mode: 'wide' | 'medium' | 'compact' } = $props();

  const groups = $derived.by(() => {
    void app.revision;
    void app.query;
    void app.filter;
    void app.category;
    void app.sort;
    return groupedItems();
  });
  const total = $derived(groups.reduce((n, g) => n + g.items.length, 0));

  const byType = $derived.by(() => {
    const m = new Map<string, number>();
    for (const i of app.items) m.set(i.type, (m.get(i.type) ?? 0) + 1);
    return m;
  });

  let catBtn = $state<HTMLButtonElement>();
  let sortBtn = $state<HTMLButtonElement>();
  let menu = $state<'cat' | 'sort' | null>(null);

  const catItems = $derived<MenuEntry[]>([
    { label: t('list.allCategories'), icon: 'grid', checked: !app.category, kbd: String(app.items.length), onselect: () => (app.category = null) },
    'sep',
    ...KINDS.filter((k) => byType.has(k.type)).map((k) => ({
      label: typeName(k.type),
      icon: k.icon,
      checked: app.category === k.type,
      kbd: String(byType.get(k.type)),
      onselect: () => (app.category = k.type),
    })),
  ]);
  const sortItems = $derived<MenuEntry[]>([
    { label: t('list.sortName'), checked: app.sort === 'name', onselect: () => (app.sort = 'name') },
    { label: t('list.sortRecent'), checked: app.sort === 'recent', onselect: () => (app.sort = 'recent') },
  ]);

  $effect(() => {
    if (app.category && !byType.has(app.category)) app.category = null;
  });

  function select(id: string) {
    app.picked = [];
    app.selected = id;
    app.editing = null;
    if (mode === 'compact') app.compactPane = 'detail';
  }

  function click(e: MouseEvent, id: string) {
    if (e.metaKey || e.ctrlKey) {
      const base = app.picked.length ? app.picked : app.selected ? [app.selected] : [];
      app.picked = base.includes(id) ? base.filter((x) => x !== id) : [...base, id];
      app.selected = id;
      if (app.picked.length === 1) select(app.picked[0]);
      return;
    }
    if (e.shiftKey && app.selected) {
      const ids = visibleItems().map((i) => i.id);
      const a = ids.indexOf(app.selected);
      const b = ids.indexOf(id);
      if (a >= 0 && b >= 0) {
        const range = ids.slice(Math.min(a, b), Math.max(a, b) + 1);
        app.picked = [...new Set([...app.picked, ...range])];
        return;
      }
    }
    select(id);
  }

  async function favorite(ids: string[], on: boolean) {
    try {
      await api.itemsFavorite(ids, on);
      await refreshItems();
    } catch (e) {
      toastError(e);
    }
  }

  const deleted = $derived(app.filter.kind === 'deleted');

  function isOn(id: string | undefined) {
    if (!id) return false;
    return app.picked.length ? app.picked.includes(id) : app.selected === id;
  }

  function context(e: MouseEvent, item: Overview) {
    e.preventDefault();
    const many = app.picked.length > 1 && app.picked.includes(item.id);
    if (deleted) {
      if (!many && (app.selected !== item.id || app.picked.length)) select(item.id);
      const ids = many ? [...app.picked] : [item.id];
      popup([
        { label: t('trash.restore'), onselect: () => restoreItems(ids) },
        'sep',
        { label: t('trash.purge'), onselect: () => (app.askDelete = ids) },
      ]);
      return;
    }
    if (many) {
      const ids = [...app.picked];
      const allFav = app.items.filter((i) => ids.includes(i.id)).every((i) => i.favorite);
      popup([
        { label: allFav ? t('pick.unfavorite') : t('pick.favorite'), onselect: () => favorite(ids, !allFav) },
        'sep',
        { label: t('common.delete'), onselect: () => trashItems(ids) },
      ]);
      return;
    }
    if (app.selected !== item.id || app.picked.length) select(item.id);
    const login = item.type === 'login';
    popup([
      ...(login ? [{ label: t('quick.copyUser'), onselect: () => copyField(item.id, 'username') }] : []),
      ...(item.hasPassword ? [{ label: t('quick.copyPassword'), onselect: () => copyField(item.id, 'password') }] : []),
      ...(item.totp ? [{ label: t('quick.copyCode'), onselect: () => copyField(item.id, 'totp') }] : []),
      ...(item.sites[0] ? [{ label: t('pick.copySite'), onselect: () => api.copyText(item.sites[0], false).catch(toastError) }] : []),
      ...(item.hasPassword || login || item.totp || item.sites[0] ? (['sep'] as const) : []),
      { label: item.favorite ? t('detail.unfavorite') : t('detail.favorite'), onselect: () => favorite([item.id], !item.favorite) },
      { label: t('common.edit'), onselect: () => ((app.selected = item.id), (app.editing = { id: item.id, type: item.type })) },
      'sep',
      { label: t('common.delete'), onselect: () => trashItems([item.id]) },
    ]);
  }
</script>

<section class="list">
  <div class="head">
    <button class="cat" class:open={menu === 'cat'} bind:this={catBtn} onclick={() => (menu = menu === 'cat' ? null : 'cat')} aria-haspopup="menu">
      <span>{app.category ? typeName(app.category) : t('list.allCategories')}</span>
      <Icon name="chevronDown" size={11} stroke={2.2} />
    </button>
    <button class="btn quiet icon sort" class:open={menu === 'sort'} bind:this={sortBtn} onclick={() => (menu = menu === 'sort' ? null : 'sort')} title={t('list.sortBy')} aria-label={t('list.sortBy')} aria-haspopup="menu">
      <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M7 5v14M3.5 15.5 7 19l3.5-3.5M13 7h8M13 12h6M13 17h4" /></svg>
    </button>
  </div>

  <div class="rows" role="listbox" aria-label={t('nav.all')}>
    {#if deleted}
      {#if app.trash.length}<p class="note">{t('trash.note')}</p>{/if}
    {/if}
    {#if deleted && !app.trash.length}
      <div class="trash-empty"><Bunny size={44} still /><p>{t('trash.empty')}</p></div>
    {:else if app.items.length === 0 && !deleted}
      <Empty title={t('list.empty')}>
        {#if mode === 'compact'}<button class="btn" onclick={() => (app.sheet = { name: 'import' })}>{t('set.import')}</button>{/if}
        <button class="btn" onclick={() => (app.sheet = { name: 'new-item' })}>{t('nav.newItem')}</button>
      </Empty>
    {:else if total === 0}
      {#if app.query}
        <Empty icon="search" tone="muted" title={t('list.noResults')} />
      {:else}
        <Empty icon={app.filter.kind === 'favorites' ? 'star' : 'folder'} tone="muted" title={t('list.empty')} />
      {/if}
    {:else}
      {#each groups as g (g.key)}
        {#if g.title}<h3 class="group">{g.title}</h3>{/if}
        {#each g.items as item, i (item.id)}
          <button
            class="row"
            class:on={isOn(item.id)}
            class:join-up={isOn(item.id) && isOn(g.items[i - 1]?.id)}
            class:join-down={isOn(item.id) && isOn(g.items[i + 1]?.id)}
            data-item={item.id}
            role="option"
            aria-selected={app.picked.length ? app.picked.includes(item.id) : app.selected === item.id}
            onclick={(e) => click(e, item.id)}
            oncontextmenu={(e) => context(e, item)}
          >
            <ItemIcon type={item.type} title={item.title} sites={item.sites} size={30} />
            <span class="text">
              <span class="title">{item.title}</span>
              <span class="subtitle">{item.subtitle || typeName(item.type)}</span>
            </span>
          </button>
        {/each}
      {/each}
    {/if}
    {#if app.unreadable}<p class="unreadable">{t('list.unreadable', { n: app.unreadable })}</p>{/if}
  </div>
</section>

{#if menu === 'cat' && catBtn}
  <Menu anchor={catBtn} items={catItems} width={232} onclose={() => (menu = null)} />
{/if}
{#if menu === 'sort' && sortBtn}
  <Menu anchor={sortBtn} items={sortItems} align="end" width={180} onclose={() => (menu = null)} />
{/if}

<style>
  .list {
    flex: 1;
    min-width: 0;
    min-height: 0;
    display: flex;
    flex-direction: column;
  }
  .head {
    flex: none;
    height: 36px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--sp-2);
    padding: 0 var(--sp-2) 0 var(--sp-2);
  }
  .cat {
    min-width: 0;
    height: 24px;
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 0 6px 0 var(--sp-2);
    border: 0;
    border-radius: var(--r-md);
    background: transparent;
    color: var(--fg-2);
    font-size: var(--text-sm);
    font-weight: var(--w-medium);
    white-space: nowrap;
  }
  .cat span {
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .cat :global(svg) {
    flex: none;
  }
  .cat:hover,
  .cat.open {
    background: var(--bg-hover);
    color: var(--fg);
  }
  .sort {
    width: 24px;
    height: 24px;
    color: var(--fg-2);
  }
  .sort.open {
    background: var(--bg-press);
  }
  .rows {
    flex: 1;
    overflow: auto;
    padding: 0 var(--sp-2) var(--sp-1);
    margin-bottom: var(--sp-2);
  }
  .group {
    margin: 0;
    padding: var(--sp-3) var(--sp-2) var(--sp-1);
    font-size: var(--text-sm);
    font-weight: var(--w-semibold);
    color: var(--fg-2);
  }
  .group:first-child {
    padding-top: var(--sp-1);
  }
  .row {
    width: 100%;
    height: var(--size-row);
    display: flex;
    align-items: center;
    gap: var(--sp-3);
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
  .row.join-up {
    border-top-left-radius: 0;
    border-top-right-radius: 0;
  }
  .row.join-down {
    border-bottom-left-radius: 0;
    border-bottom-right-radius: 0;
  }
  .text {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 1px;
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
    font-size: var(--text-sm);
    color: var(--fg-2);
  }
  .trash-empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--sp-2);
    padding: var(--sp-10) var(--sp-5);
    color: var(--fg-2);
    font-size: var(--text-md);
    font-weight: var(--w-medium);
  }
  .trash-empty p {
    margin: 0;
  }
  .trash-empty :global(.bunny) {
    filter: grayscale(0.6);
    opacity: 0.6;
  }
  .note {
    margin: 0;
    padding: var(--sp-1) var(--sp-2) var(--sp-2);
    font-size: var(--text-sm);
    line-height: 1.45;
    color: var(--fg-2);
  }
  .unreadable {
    padding: var(--sp-2);
    font-size: var(--text-sm);
    color: var(--fg-2);
  }
</style>
