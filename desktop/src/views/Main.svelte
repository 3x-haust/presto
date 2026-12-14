<script lang="ts">
  import { onMount } from 'svelte';
  import Sidebar from './Sidebar.svelte';
  import ItemList from './ItemList.svelte';
  import ItemDetail from './ItemDetail.svelte';
  import ItemEditor from './ItemEditor.svelte';
  import Watchtower from './Watchtower.svelte';
  import Activity from './Activity.svelte';
  import Generator from './Generator.svelte';
  import Settings from './Settings.svelte';
  import Sheets from './Sheets.svelte';
  import Toolbar from './Toolbar.svelte';
  import Picked from './Picked.svelte';
  import Modal from '../components/Modal.svelte';
  import Icon from '../components/Icon.svelte';
  import { api, inTauri, on, onFileDrop, pickFile } from '../lib/api';
  import { t } from '../lib/i18n';
  import { app, closeSettings, lockNow, openSettings, refreshBrowser, refreshItems, remember, toast, toastError, visibleItems } from '../lib/state.svelte';
  import { cmdKey, isMac, typingTarget } from '../lib/util';
  import { platform } from '../lib/platform';

  let width = $state(window.innerWidth);
  let dropping = $state(false);
  const mode = $derived(width >= 900 ? 'wide' : width >= 640 ? 'medium' : 'compact');
  const fakeChrome = !inTauri && platform === 'mac' && new URLSearchParams(location.search).get('chrome') !== '0';
  const inset = (inTauri && isMac) || fakeChrome;
  const itemsPage = $derived(app.page.kind === 'items');
  const sideHidden = $derived(mode === 'wide' && app.sidebarHidden);
  const sideW = $derived(mode === 'wide' && !app.sidebarHidden ? app.sideWidth : 0);
  const SIDE_DEFAULT = 232;
  let resizing = $state(false);
  let snapping = $state(false);
  let snapTimer: ReturnType<typeof setTimeout> | undefined;

  function grip(e: PointerEvent) {
    if (e.button !== 0) return;
    e.preventDefault();
    const el = e.currentTarget as HTMLElement;
    el.setPointerCapture(e.pointerId);
    resizing = true;
    const start = app.sideWidth;
    const move = (ev: PointerEvent) => {
      const hide = ev.clientX < 130;
      if (hide !== app.sidebarHidden) {
        app.sidebarHidden = hide;
        snapping = true;
        clearTimeout(snapTimer);
        snapTimer = setTimeout(() => (snapping = false), 260);
      }
      app.sideWidth = hide ? start : Math.round(Math.min(360, Math.max(180, ev.clientX)));
    };
    const up = () => {
      resizing = false;
      el.removeEventListener('pointermove', move);
      el.removeEventListener('pointerup', up);
      el.removeEventListener('pointercancel', up);
      remember('sideWidth', app.sideWidth);
      remember('sidebarHidden', app.sidebarHidden);
    };
    el.addEventListener('pointermove', move);
    el.addEventListener('pointerup', up);
    el.addEventListener('pointercancel', up);
  }

  function toggleSidebar() {
    if (mode === 'wide') remember('sidebarHidden', !app.sidebarHidden);
    else app.compactPane = app.compactPane === 'nav' ? 'list' : 'nav';
  }

  $effect(() => {
    const side = sideW;
    const list = (itemsPage || app.page.kind === 'settings') && mode !== 'compact' ? 300 : 0;
    const left = side + list;
    document.documentElement.style.setProperty('--toast-x', mode === 'compact' ? '50%' : `${left + (width - left) / 2}px`);
    return () => document.documentElement.style.removeProperty('--toast-x');
  });

  function itemCommand(name: string) {
    if (app.page.kind !== 'items') return;
    window.dispatchEvent(new CustomEvent('presto-command', { detail: name }));
  }

  async function openShareFile() {
    const p = await pickFile([{ name: 'Presto share', extensions: ['prestoshare'] }]);
    if (p) app.sheet = { name: 'receive', path: p };
  }

  function handleDrop(paths: string[]) {
    dropping = false;
    const p = paths[0];
    if (!p) return;
    if (p.endsWith('.prestoshare')) app.sheet = { name: 'receive', path: p };
    else if (/\.(csv|json)$/i.test(p)) app.sheet = { name: 'import', path: p };
  }

  onMount(() => {
    const offs: (() => void)[] = [];
    on('menu', (p: { action: string }) => {
      switch (p.action) {
        case 'new':
          app.sheet = { name: 'new-item' };
          break;
        case 'open-share':
          openShareFile();
          break;
        case 'import':
          app.sheet = { name: 'import' };
          break;
        case 'export':
          app.sheet = { name: 'export' };
          break;
        case 'settings':
          openSettings();
          break;
        case 'find':
          app.page = { kind: 'items' };
          document.getElementById('search')?.focus();
          break;
        case 'generator':
          app.page = { kind: 'generator' };
          break;
        case 'watchtower':
          app.page = { kind: 'watchtower' };
          break;
        case 'activity':
          app.page = { kind: 'activity' };
          break;
        case 'sidebar':
          toggleSidebar();
          break;
        case 'open-fill':
        case 'copy-password':
        case 'copy-username':
        case 'copy-code':
        case 'edit':
          itemCommand(p.action);
          break;
      }
    }).then((off) => offs.push(off));
    on('remote', (p: { action: string; page?: string; section?: string | null; text?: string; type?: string | null }) => {
      app.compactPane = 'list';
      switch (p.action) {
        case 'open':
          if (p.page === 'settings') openSettings(p.section ?? undefined);
          else {
            app.page = { kind: p.page as 'items' | 'watchtower' | 'generator' | 'activity' };
            app.editing = null;
          }
          break;
        case 'search':
          app.page = { kind: 'items' };
          app.editing = null;
          app.query = p.text ?? '';
          break;
        case 'new':
          app.page = { kind: 'items' };
          if (p.type) app.editing = { id: null, type: p.type };
          else app.sheet = { name: 'new-item' };
          break;
        case 'import':
          app.sheet = { name: 'import' };
          break;
        case 'export':
          app.sheet = { name: 'export' };
          break;
      }
    }).then((off) => offs.push(off));
    onFileDrop(handleDrop).then((off) => offs.push(off));
    const opened = async () => {
      const p = await api.takeOpenedFile().catch(() => null);
      if (p) handleDrop([p]);
    };
    opened();
    on('open-file', opened).then((off) => offs.push(off));
    if (inTauri) {
      import('@tauri-apps/api/webview').then(({ getCurrentWebview }) =>
        getCurrentWebview()
          .onDragDropEvent((e) => {
            if (e.payload.type === 'enter' || e.payload.type === 'over') dropping = true;
            else if (e.payload.type === 'leave') dropping = false;
          })
          .then((off) => offs.push(off)),
      );
    }
    if (!inTauri) {
      const fake = () => (dropping = true);
      window.addEventListener('presto-mock-drop', fake);
      offs.push(() => window.removeEventListener('presto-mock-drop', fake));
    }
    const resize = () => (width = window.innerWidth);
    window.addEventListener('resize', resize);
    refreshBrowser();
    const focus = () => refreshBrowser();
    window.addEventListener('focus', focus);
    offs.push(() => window.removeEventListener('focus', focus));
    return () => {
      offs.forEach((f) => f());
      window.removeEventListener('resize', resize);
    };
  });

  const asking = $derived(app.askDelete ? app.items.filter((i) => app.askDelete!.includes(i.id)) : []);

  async function removeAsked() {
    const ids = app.askDelete ?? [];
    app.askDelete = null;
    try {
      const r = await api.itemsDelete(ids);
      app.picked = [];
      if (app.selected && ids.includes(app.selected)) app.selected = null;
      if (mode === 'compact') app.compactPane = 'list';
      await refreshItems();
      if (ids.length > 1) toast(t('pick.deleted', { n: r.deleted }), 'info');
    } catch (e) {
      toastError(e);
    }
  }

  function keys(e: KeyboardEvent) {
    if (app.sheet || app.prompts.length || app.askDelete) return;
    const cmd = cmdKey(e);
    if (cmd && !e.shiftKey && e.key.toLowerCase() === 'a' && itemsPage && !app.editing && !typingTarget(e)) {
      e.preventDefault();
      app.picked = visibleItems().map((i) => i.id);
    } else if (e.key === 'Escape' && app.picked.length && !typingTarget(e) && !document.querySelector('[role="dialog"], [role="menu"]')) {
      e.preventDefault();
      app.picked = [];
    } else if (app.picked.length > 1 && !typingTarget(e) && (e.key === 'Delete' || (cmd && e.key === 'Backspace'))) {
      e.preventDefault();
      app.askDelete = [...app.picked];
    } else if (cmd && e.key.toLowerCase() === 'f') {
      e.preventDefault();
      app.page = { kind: 'items' };
      app.compactPane = 'list';
      setTimeout(() => document.getElementById('search')?.focus());
    } else if (cmd && e.key.toLowerCase() === 'n') {
      e.preventDefault();
      app.sheet = { name: 'new-item' };
    } else if (cmd && !e.altKey && e.code === 'KeyL') {
      e.preventDefault();
      lockNow();
    } else if (cmd && e.ctrlKey && e.code === 'KeyS' && isMac) {
      e.preventDefault();
      toggleSidebar();
    } else if (cmd && e.key === ',') {
      e.preventDefault();
      openSettings();
    } else if (e.key === 'Escape' && app.page.kind === 'settings' && !typingTarget(e) && !document.querySelector('[role="dialog"], [role="menu"]')) {
      e.preventDefault();
      closeSettings();
    } else if (cmd && e.key.toLowerCase() === 'o') {
      e.preventDefault();
      openShareFile();
    } else if (!cmd && !typingTarget(e) && itemsPage && !app.editing && (e.key === 'ArrowDown' || e.key === 'ArrowUp')) {
      const list = visibleItems();
      if (!list.length) return;
      e.preventDefault();
      app.picked = [];
      const i = list.findIndex((x) => x.id === app.selected);
      const next = e.key === 'ArrowDown' ? Math.min(list.length - 1, i + 1) : Math.max(0, i - 1);
      app.selected = list[i < 0 ? 0 : next].id;
      document.querySelector(`[data-item="${app.selected}"]`)?.scrollIntoView({ block: 'nearest' });
    } else if (!cmd && !typingTarget(e) && e.key === 'Enter' && app.selected && mode === 'compact') {
      app.compactPane = 'detail';
    }
  }
</script>

<svelte:window onkeydown={keys} />

<div class="main {mode}" class:inset class:items={itemsPage} class:side-hidden={sideHidden} class:resizing={resizing && !snapping} data-pane={app.compactPane} style="--side:{sideW}px; --side-full:{app.sideWidth}px">
  {#if fakeChrome}
    <div class="lights" aria-hidden="true"><i></i><i></i><i></i></div>
  {/if}

  {#if mode === 'wide'}
    <div class="side" inert={app.sidebarHidden}><Sidebar {mode} /></div>
    {#if !app.sidebarHidden || resizing}
      <div class="grip" role="separator" aria-orientation="vertical" aria-label={t('nav.resizeSidebar')} onpointerdown={grip} ondblclick={() => remember('sideWidth', SIDE_DEFAULT)}></div>
    {/if}
  {:else if app.compactPane === 'nav'}
    <div class="drawer-backdrop" role="presentation" onclick={() => (app.compactPane = 'list')}></div>
    <div class="drawer"><Sidebar {mode} /></div>
  {/if}

  <div class="right">
    {#if itemsPage}
      <div class="body">
        {#if mode !== 'compact' || app.compactPane !== 'detail'}
          <div class="listcol">
            <Toolbar {mode} sideButton={mode !== 'wide' || sideHidden} />
            <ItemList {mode} />
          </div>
        {/if}
        {#if mode !== 'compact' || app.compactPane === 'detail'}
          <section class="detail">
            {#if app.editing}
              {#key `${app.editing.id}:${app.editing.type}`}<ItemEditor {mode} />{/key}
            {:else if app.picked.length > 1}
              <Picked />
            {:else}
              <ItemDetail {mode} />
            {/if}
          </section>
        {/if}
      </div>
    {:else}
      <section class="page">
        <Toolbar {mode} sideButton={mode === 'wide' ? sideHidden : app.page.kind !== 'settings'} back={app.page.kind === 'settings' && (mode !== 'wide' || sideHidden)} bare />
        {#if app.page.kind === 'watchtower'}<Watchtower />
        {:else if app.page.kind === 'activity'}<Activity />
        {:else if app.page.kind === 'generator'}<Generator />
        {:else if app.page.kind === 'settings'}<Settings section={app.page.section} {mode} nav={mode !== 'wide' || sideHidden} />
        {/if}
      </section>
    {/if}
  </div>

  {#if dropping}
    <div class="dropzone">
      <div><Icon name="download" size={28} /><b>{t('drop.title')}</b><span>{t('drop.body')}</span></div>
    </div>
  {/if}
</div>

<Sheets />

{#if app.askDelete && asking.length}
  <Modal title={asking.length === 1 ? t('detail.deleteTitle', { title: asking[0].title }) : t('pick.deleteTitle', { n: asking.length })} onclose={() => (app.askDelete = null)} width={380}>
    <p>{t('detail.deleteBody')}</p>
    {#snippet footer()}
      <button class="btn" onclick={() => (app.askDelete = null)}>{t('common.cancel')}</button>
      <button class="btn danger" onclick={removeAsked}>{t('common.delete')}</button>
    {/snippet}
  </Modal>
{/if}

<style>
  .main {
    position: relative;
    height: 100%;
    display: grid;
    grid-template-columns: var(--side) minmax(0, 1fr);
    grid-template-rows: minmax(0, 1fr);
    transition: grid-template-columns var(--dur-slow) var(--ease-out);
    overflow: hidden;
    padding-top: var(--h-osbar);
    background:
      radial-gradient(28% 34% at 4% 104%, var(--glow-c), transparent 72%),
      radial-gradient(24% 26% at 20% 106%, var(--glow-a), transparent 72%),
      var(--bg-window);
  }
  .main.resizing {
    transition: none;
    cursor: col-resize;
    user-select: none;
  }
  .main.resizing .right {
    transition: none;
  }
  .side {
    min-width: 0;
    height: 100%;
    overflow: hidden;
    transition: opacity var(--dur-slow) var(--ease-out);
  }
  .side :global(.sidebar) {
    width: var(--side-full);
  }
  .side[inert] {
    opacity: 0;
  }
  .grip {
    position: absolute;
    top: var(--h-osbar);
    bottom: 0;
    left: calc(var(--side) - 4px);
    z-index: 5;
    width: 8px;
    cursor: col-resize;
    -webkit-app-region: no-drag;
    touch-action: none;
  }
  .main.medium,
  .main.compact {
    grid-template-columns: minmax(0, 1fr);
  }
  .right {
    min-width: 0;
    height: 100%;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    padding: var(--gap) var(--gap) var(--gap) 0;
    transition: padding var(--dur-slow) var(--ease-out);
  }
  .side-hidden .right,
  .medium .right {
    padding-left: var(--gap);
  }
  .compact .right {
    padding: 0;
  }
  .body {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: var(--w-list) minmax(0, 1fr);
    gap: var(--gap);
  }
  .compact .body {
    grid-template-columns: minmax(0, 1fr);
  }
  .listcol {
    min-width: 0;
    min-height: 0;
    display: flex;
    flex-direction: column;
    background: var(--bg-panel);
    border-radius: var(--r-xl);
    box-shadow: var(--panel-shadow);
    overflow: hidden;
  }
  .detail,
  .page {
    min-width: 0;
    min-height: 0;
    height: 100%;
    overflow: hidden;
    display: flex;
    flex-direction: column;
    background: var(--bg-panel);
    border-radius: var(--r-xl);
    box-shadow: var(--panel-shadow);
  }
  .page {
    flex: 1;
  }
  .compact .listcol,
  .compact .detail,
  .compact .page {
    border-radius: 0;
    box-shadow: none;
  }

  .lights {
    position: fixed;
    top: 26px;
    left: 14px;
    z-index: 100;
    display: flex;
    gap: 8px;
  }
  .lights i {
    width: 12px;
    height: 12px;
    border-radius: 50%;
    background: #ff5f57;
    box-shadow: inset 0 0 0 0.5px rgba(0, 0, 0, 0.15);
  }
  .lights i:nth-child(2) {
    background: #febc2e;
  }
  .lights i:nth-child(3) {
    background: #28c840;
  }
  .drawer-backdrop {
    position: fixed;
    inset: 0;
    z-index: 30;
    background: var(--bg-backdrop);
    animation: fade-in var(--dur) var(--ease);
  }
  .drawer {
    position: fixed;
    top: 0;
    bottom: 0;
    left: 0;
    z-index: 31;
    width: min(280px, 85vw);
    padding-top: env(safe-area-inset-top);
    padding-bottom: env(safe-area-inset-bottom);
    background: var(--bg-window);
    display: flex;
    box-shadow: var(--shadow-lg);
    animation: drawer-in var(--dur-slow) var(--ease-out);
  }
  .drawer :global(.sidebar) {
    width: 100%;
  }
  @keyframes drawer-in {
    from {
      transform: translateX(-100%);
    }
  }
  .dropzone {
    position: absolute;
    inset: 0;
    z-index: 40;
    display: grid;
    place-items: center;
    background: color-mix(in srgb, var(--bg-window) 72%, transparent);
    backdrop-filter: blur(14px) saturate(1.2);
    -webkit-backdrop-filter: blur(14px) saturate(1.2);
    animation: fade-in var(--dur) var(--ease);
  }
  .dropzone div {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--sp-1);
    padding: var(--sp-8) var(--sp-10);
    border-radius: var(--r-2xl);
    background: var(--bg-panel);
    box-shadow: var(--shadow-lg);
    color: var(--fg);
    font-size: var(--text-lg);
    animation: pop var(--dur-slow) var(--ease-spring);
  }
  .dropzone div :global(svg) {
    margin-bottom: var(--sp-2);
    color: var(--accent-press);
  }
  .dropzone span {
    color: var(--fg-2);
    font-size: var(--text-md);
  }
</style>
