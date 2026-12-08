<script lang="ts">
  import { onMount } from 'svelte';
  import Icon from '../components/Icon.svelte';
  import ItemIcon from '../components/ItemIcon.svelte';
  import { api, failOf, inTauri, on, openSite } from '../lib/api';
  import { errorText, t, typeName } from '../lib/i18n';
  import { app, refreshAll } from '../lib/state.svelte';
  import { isMac, kb, tip } from '../lib/util';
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
      const r = await api.itemCopy(item.id, field);
      note = { text: r.clearsIn ? `${t('common.copied')} · ${t('copy.clears', { n: r.clearsIn })}` : t('common.copied'), tone: 'ok' };
      setTimeout(hide, 650);
    } catch (e) {
      note = { text: errorText(failOf(e)), tone: 'error' };
    }
  }

  function open(item: Overview) {
    if (item.sites[0]) openSite(item.sites[0]);
    hide();
  }

  function main(item: Overview) {
    if (item.type === 'login' && item.sites[0]) open(item);
    else copy(item, item.hasPassword ? 'password' : 'username');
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
    const cmd = isMac ? e.metaKey : e.ctrlKey;
    if (e.key === 'ArrowDown') {
      e.preventDefault();
      index = Math.min(results.length - 1, index + 1);
    } else if (e.key === 'ArrowUp') {
      e.preventDefault();
      index = Math.max(0, index - 1);
    } else if (e.key === 'Enter' && sel) {
      e.preventDefault();
      if (e.shiftKey) copy(sel, 'username');
      else if (e.altKey) copy(sel, 'totp');
      else main(sel);
    } else if (cmd && e.code === 'KeyC' && sel) {
      const box = input;
      if (!e.shiftKey && !e.altKey && box && box.selectionStart !== box.selectionEnd) return;
      e.preventDefault();
      if (e.shiftKey) copy(sel, 'username');
      else if (e.altKey) {
        if (sel.totp) copy(sel, 'totp');
      } else copy(sel, sel.hasPassword ? 'password' : 'username');
    }
  }

  const fills = $derived(!!sel && sel.type === 'login' && !!sel.sites[0]);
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
        <span class="lockbadge"><Icon name="lock" size={28} stroke={1.25} /></span>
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
            onclick={() => main(item)}
            onkeydown={() => {}}
          >
            <ItemIcon type={item.type} title={item.title} sites={item.sites} size={32} fav={item.favorite} />
            <span class="text">
              <b>{item.title}</b>
              <span class="faint">{item.subtitle || typeName(item.type)}</span>
            </span>
            {#if i === index}
              <span class="acts">
                {#if item.hasPassword && item.type === 'login' && item.sites[0]}<button class="btn quiet icon" title={tip(t('quick.copyPassword'), '⌘C')} aria-label={t('quick.copyPassword')} onclick={(e) => (e.stopPropagation(), copy(item, 'password'))}><Icon name="copy" size={15} /></button>{/if}
                <span class="kbd enter">↩</span>
              </span>
            {/if}
          </li>
        {/each}
      </ul>
    {/if}
    {#if note}<div class="note {note.tone}"><Icon name={note.tone === 'ok' ? 'check' : 'alert'} size={14} />{note.text}</div>
    {:else if !locked && sel}
      <div class="hints">
        <span><span class="kbd">↩</span>{fills ? t('detail.openFill') : sel.hasPassword ? t('quick.copyPassword') : t('quick.copyUser')}</span>
        {#if sel.hasPassword}<span><span class="kbd">{kb('⌘C')}</span>{fills ? t('quick.copyPassword') : t('quick.copy')}</span>{/if}
        {#if sel.type === 'login' && sel.subtitle}<span><span class="kbd">{kb('⇧⌘C')}</span>{t('quick.copyUser')}</span>{/if}
        {#if sel.totp}<span><span class="kbd">{kb('⌥⌘C')}</span>{t('quick.copyCode')}</span>{/if}
      </div>
    {/if}
  </div>
</div>
<style>
  .stage {
    height: 100%;
    padding: 10px;
  }
  .stage.fake {
    display: grid;
    place-items: center;
    padding: 20px;
    background: var(--bg-sunken);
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
    border-radius: 12px;
    background: var(--bg-elev);
    box-shadow: var(--shadow-lg);
    animation: pop var(--dur) var(--ease-out);
  }
  .bar {
    flex: none;
    display: flex;
    align-items: center;
    gap: var(--sp-3);
    height: 52px;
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
    --ring: var(--bg-elev);
    display: flex;
    align-items: center;
    gap: 11px;
    height: 50px;
    padding: 0 10px;
    border-radius: var(--r-lg);
  }
  li.on {
    --ring: var(--row-selected);
    background: var(--row-selected);
  }
  .text {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    line-height: 1.25;
  }
  .text b {
    font-weight: var(--w-semibold);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .text span {
    font-size: var(--text-sm);
    color: var(--fg-2);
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
  .acts .kbd.enter {
    min-width: 22px;
    height: 20px;
    margin-left: 2px;
    background: transparent;
    box-shadow: inset 0 0 0 1px var(--border-strong);
    color: var(--fg-2);
    font-size: var(--text-xs);
  }
  .hints {
    flex: none;
    display: flex;
    align-items: center;
    gap: var(--sp-4);
    height: 32px;
    padding: 0 var(--sp-4);
    overflow: hidden;
    border-top: 1px solid var(--border);
    font-size: var(--text-xs);
    color: var(--fg-2);
    white-space: nowrap;
  }
  .hints > span {
    display: inline-flex;
    align-items: center;
    gap: 5px;
  }
  .hints .kbd {
    letter-spacing: 0.04em;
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
    display: flex;
    color: var(--fg-3);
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
    color: var(--accent-text);
  }
  .note.error {
    color: var(--danger);
  }
</style>
