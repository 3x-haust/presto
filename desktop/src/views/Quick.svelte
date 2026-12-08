<script lang="ts">
  import { onMount } from 'svelte';
  import Icon from '../components/Icon.svelte';
  import ItemIcon from '../components/ItemIcon.svelte';
  import { api, failOf, inTauri, on, openSite } from '../lib/api';
  import { errorText, t, typeName } from '../lib/i18n';
  import { app, refreshAll } from '../lib/state.svelte';
  import { isMac } from '../lib/util';
  import type { Overview } from '../lib/types';

  let q = $state('');
  let index = $state(0);
  let input = $state<HTMLInputElement>();
  let note = $state<{ text: string; tone: 'ok' | 'error' } | null>(null);

  const locked = $derived(!app.status || app.status.locked || !app.status.exists);
  const results = $derived.by(() => {
    const s = q.trim().toLowerCase();
    const list = app.items.filter(
      (i) =>
        !s ||
        i.title.toLowerCase().includes(s) ||
        i.subtitle.toLowerCase().includes(s) ||
        i.sites.some((x) => x.toLowerCase().includes(s)),
    );
    const rank = (i: Overview) => (s && i.title.toLowerCase().startsWith(s) ? 0 : 1) + (i.favorite ? 0 : 0.5);
    return [...list].sort((a, b) => rank(a) - rank(b) || b.updatedAt - a.updatedAt).slice(0, 8);
  });
  const sel = $derived(results[Math.min(index, results.length - 1)]);

  $effect(() => {
    void q;
    index = 0;
  });

  async function reset() {
    q = '';
    index = 0;
    note = null;
    await refreshAll();
    setTimeout(() => input?.focus(), 20);
  }

  onMount(() => {
    if (inTauri) {
      document.documentElement.style.background = 'transparent';
      document.body.style.background = 'transparent';
    }
    let off: (() => void) | undefined;
    on('quick-open', reset).then((f) => (off = f));
    const focus = () => reset();
    window.addEventListener('focus', focus);
    setTimeout(() => input?.focus(), 50);
    return () => {
      off?.();
      window.removeEventListener('focus', focus);
    };
  });

  function hide() {
    api.hideQuick().catch(() => {});
  }

  async function copy(item: Overview, field: 'password' | 'username' | 'totp') {
    try {
      await api.itemCopy(item.id, field);
      note = { text: t('common.copied'), tone: 'ok' };
      setTimeout(hide, 350);
    } catch (e) {
      note = { text: errorText(failOf(e)), tone: 'error' };
    }
  }

  function open(item: Overview) {
    if (item.sites[0]) openSite(item.sites[0]);
    hide();
  }

  function keys(e: KeyboardEvent) {
    if (e.key === 'Escape') {
      e.preventDefault();
      if (q) q = '';
      else hide();
      return;
    }
    if (locked) {
      if (e.key === 'Enter') api.showMain();
      return;
    }
    if (e.key === 'ArrowDown') {
      e.preventDefault();
      index = Math.min(results.length - 1, index + 1);
    } else if (e.key === 'ArrowUp') {
      e.preventDefault();
      index = Math.max(0, index - 1);
    } else if (e.key === 'Enter' && sel) {
      e.preventDefault();
      if (e.metaKey || e.ctrlKey) open(sel);
      else if (e.shiftKey) copy(sel, 'username');
      else if (e.altKey) copy(sel, 'totp');
      else copy(sel, sel.hasPassword ? 'password' : 'username');
    }
  }

  const k = isMac ? { cmd: '⌘', shift: '⇧', alt: '⌥', enter: '↩' } : { cmd: 'Ctrl+', shift: 'Shift+', alt: 'Alt+', enter: 'Enter' };
</script>

<svelte:window onkeydown={keys} />

<div class="stage" class:fake={!inTauri}>
  <div class="panel">
    <div class="bar drag">
      <Icon name="search" size={18} />
      <input
        bind:this={input}
        bind:value={q}
        placeholder={t('quick.placeholder')}
        disabled={locked}
        autocomplete="off"
        spellcheck="false"
      />
      <span class="kbd">esc</span>
    </div>

    {#if locked}
      <div class="locked">
        <span class="lockbadge"><Icon name="lock" size={22} /></span>
        <p>{t('quick.locked')}</p>
        <button class="btn primary" onclick={() => api.showMain()}>{t('quick.openApp')}</button>
      </div>
    {:else if results.length === 0}
      <div class="locked"><p class="faint">{t('quick.empty')}</p></div>
    {:else}
      <ul class="results" role="listbox">
        {#each results as item, i (item.id)}
          <li
            role="option"
            aria-selected={i === index}
            class:on={i === index}
            onmousemove={() => (index = i)}
            onclick={() => copy(item, item.hasPassword ? 'password' : 'username')}
            onkeydown={() => {}}
          >
            <ItemIcon type={item.type} title={item.title} size={30} />
            <span class="text">
              <b>{item.title}</b>
              <span class="faint">{item.subtitle || typeName(item.type)}</span>
            </span>
            {#if i === index}
              <span class="acts">
                {#if item.hasPassword}<button class="btn quiet sm" onclick={(e) => (e.stopPropagation(), copy(item, 'password'))}>{t('quick.copyPassword')} <span class="kbd">{k.enter}</span></button>{/if}
                {#if item.subtitle && item.type === 'login'}<button class="btn quiet sm" onclick={(e) => (e.stopPropagation(), copy(item, 'username'))}>{t('quick.copyUser')} <span class="kbd">{k.shift}{k.enter}</span></button>{/if}
                {#if item.totp}<button class="btn quiet sm" onclick={(e) => (e.stopPropagation(), copy(item, 'totp'))}>{t('quick.copyCode')} <span class="kbd">{k.alt}{k.enter}</span></button>{/if}
                {#if item.sites[0]}<button class="btn quiet icon" title={t('quick.openSite')} onclick={(e) => (e.stopPropagation(), open(item))}><Icon name="external" /></button>{/if}
              </span>
            {/if}
          </li>
        {/each}
      </ul>
    {/if}
    {#if note}<div class="note {note.tone}"><Icon name={note.tone === 'ok' ? 'check' : 'alert'} size={14} />{note.text}</div>{/if}
  </div>
</div>

<style>
  .stage {
    height: 100%;
    padding: 10px;
  }
  .stage.fake {
    display: grid;
    place-items: start center;
    padding: 80px 20px;
    background:
      radial-gradient(circle at 20% 10%, color-mix(in srgb, var(--hue-violet) 45%, transparent), transparent 55%),
      radial-gradient(circle at 85% 90%, color-mix(in srgb, var(--hue-teal) 40%, transparent), transparent 55%),
      var(--bg-sunken);
  }
  .fake .panel {
    width: min(600px, 100%);
    height: auto;
    max-height: 400px;
  }
  .panel {
    height: 100%;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    border-radius: 14px;
    background: color-mix(in srgb, var(--bg-elev) 94%, transparent);
    backdrop-filter: blur(30px) saturate(1.6);
    -webkit-backdrop-filter: blur(30px) saturate(1.6);
    box-shadow:
      var(--shadow-lg),
      0 0 0 0.5px var(--border-strong);
    animation: pop var(--dur) var(--ease-out);
  }
  .bar {
    flex: none;
    display: flex;
    align-items: center;
    gap: var(--sp-3);
    height: 56px;
    padding: 0 var(--sp-4);
    color: var(--fg-3);
    border-bottom: 1px solid var(--border);
  }
  .bar input {
    flex: 1;
    min-width: 0;
    border: 0;
    outline: 0;
    background: transparent;
    font-size: var(--text-xl);
    color: var(--fg);
    -webkit-app-region: no-drag;
  }
  .bar input::placeholder {
    color: var(--fg-3);
  }
  .results {
    flex: 1;
    margin: 0;
    padding: var(--sp-2);
    list-style: none;
    overflow: auto;
  }
  li {
    display: flex;
    align-items: center;
    gap: var(--sp-3);
    height: 46px;
    padding: 0 var(--sp-2);
    border-radius: var(--r-md);
  }
  li.on {
    background: var(--bg-selected);
  }
  .text {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    line-height: 1.25;
  }
  .text b {
    font-weight: var(--w-medium);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .text span {
    font-size: var(--text-sm);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .acts {
    display: flex;
    align-items: center;
    gap: 2px;
    animation: fade-in var(--dur-fast) var(--ease);
  }
  .btn.sm {
    height: 26px;
    padding: 0 var(--sp-2);
    font-size: var(--text-xs);
    gap: var(--sp-1);
  }
  .acts .kbd {
    font-size: 10px;
  }
  @media (max-width: 520px) {
    .acts .btn.sm .kbd {
      display: none;
    }
  }
  .locked {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--sp-3);
    padding: var(--sp-8);
  }
  .lockbadge {
    width: 48px;
    height: 48px;
    display: grid;
    place-items: center;
    border-radius: var(--r-full);
    background: var(--accent-soft);
    color: var(--accent-text);
  }
  .note {
    display: flex;
    align-items: center;
    gap: var(--sp-1);
    padding: var(--sp-2) var(--sp-4);
    font-size: var(--text-sm);
    border-top: 1px solid var(--border);
  }
  .note.ok {
    color: var(--ok);
  }
  .note.error {
    color: var(--danger);
  }
</style>
