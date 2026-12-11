<script lang="ts">
  import { onMount } from 'svelte';
  import raw from '../assets/symbol.svg?raw';
  import Icon from '../components/Icon.svelte';
  import { api, inTauri, on } from '../lib/api';
  import { lang, t } from '../lib/i18n';

  type Start = { mode: 'ext' | 'export'; name: string };
  type View = { show: boolean; key: 'press' | 'menu' | 'save' | 'auth'; label: string | null; labels: string[]; aimed: boolean; up: boolean; trusted: boolean; more: boolean };

  const q = new URLSearchParams(location.search);
  let start = $state<Start>({ mode: (q.get('guide') as Start['mode']) ?? 'export', name: q.get('name') ?? 'Chrome' });
  let view = $state<View | null>(
    q.get('key')
      ? { show: true, key: q.get('key') as View['key'], label: q.get('label'), labels: (q.get('labels') ?? '').split(','), aimed: q.get('aimed') === '1', up: q.get('up') !== '0', trusted: true, more: q.get('more') === '1' }
      : null,
  );
  let done = $state(q.get('done') ?? '');

  const symbol = raw.replace(/width="[\d.]+" height="[\d.]+"/, 'width="100%" height="100%" aria-hidden="true"').replaceAll('presto-sym', 'pointer-sym');

  function object(word: string) {
    const last = [...word.replace(/[…\s.]+$/, '')].pop() ?? '';
    const code = last.charCodeAt(0) - 0xac00;
    if (code < 0 || code > 11171) return '을(를)';
    return code % 28 ? '을' : '를';
  }

  const name = $derived(view?.label ?? view?.labels[lang === 'ko' ? 0 : 1] ?? view?.labels[0] ?? '');

  const title = $derived.by(() => {
    if (done) return done;
    if (!view) return '';
    if (view.key === 'auth') return t('pointer.auth');
    if (lang === 'ko') return `${view.key === 'menu' ? '메뉴 막대에서 ' : ''}「${name}」${object(name)} 누르세요`;
    return `${view.key === 'menu' ? 'In the menu bar, click ' : 'Click '}${name}`;
  });

  const then = $derived(done ? t('buddy.home') : view?.key === 'save' ? t('pointer.keepDownloads') : start.mode === 'ext' ? t('pointer.waitExt') : t('pointer.waitFile'));

  function close() {
    api.pointerHide(false).catch(() => {});
  }

  onMount(() => {
    document.documentElement.style.background = 'transparent';
    document.body.style.background = 'transparent';
    if (!inTauri) return;
    const offs: (() => void)[] = [];
    on('pointer-start', (g: Start) => {
      start = g;
      view = null;
      done = '';
    }).then((f) => offs.push(f));
    on('pointer', (v: View) => (view = v)).then((f) => offs.push(f));
    on('pointer-done', (p: { text: string }) => {
      done = p.text;
      setTimeout(() => api.pointerHide(true).catch(() => {}), 1800);
    }).then((f) => offs.push(f));
    return () => offs.forEach((f) => f());
  });
</script>

{#if view || done}
  <div class="bar" class:hidden={!done && !view?.show} class:down={!done && view && !view.up}>
    <button class="close" onclick={close} title={t('guide.back')} aria-label={t('guide.back')}><Icon name="x" size={14} stroke={2} /></button>
    <span class="words">
      <span class="title">{title}</span>
      {#if then}<span class="then">{then}</span>{/if}
    </span>
    {#if done}
      <span class="mark ok"><Icon name="check" size={16} stroke={2.4} /></span>
    {:else if view?.aimed}
      <span class="mark"><svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 19V5M6 11l6-6 6 6" /></svg></span>
    {:else if view?.more}
      <button class="mark next" onclick={() => api.pointerNext().catch(() => {})} title={t('common.next')} aria-label={t('common.next')}><Icon name="arrowRight" size={16} stroke={2.2} /></button>
    {:else}
      <span class="bunny">{@html symbol}</span>
    {/if}
  </div>
{/if}

<style>
  :global(html),
  :global(body),
  :global(#app) {
    background: transparent !important;
    overflow: hidden;
  }
  .bar {
    position: fixed;
    inset: 0;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0 14px 0 8px;
    background: var(--bg-panel);
    box-shadow: inset 0 0 0 1px var(--border-strong);
    border-radius: var(--r-md);
    color: var(--fg);
    transition: opacity var(--dur) var(--ease);
    cursor: default;
    user-select: none;
    -webkit-user-select: none;
  }
  .bar.hidden {
    opacity: 0;
  }
  .close {
    flex: none;
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    padding: 0;
    border: 0;
    border-radius: var(--r-sm);
    background: none;
    color: var(--fg-3);
  }
  .close:hover {
    color: var(--fg);
    background: var(--bg-hover);
  }
  .words {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .title {
    font-size: 14px;
    font-weight: var(--w-semibold);
    line-height: 18px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .then {
    font-size: 12px;
    line-height: 16px;
    color: var(--fg-2);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .mark {
    flex: none;
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
    border: 0;
    padding: 0;
    border-radius: var(--r-sm);
    background: var(--fg);
    color: var(--bg-panel);
    animation: nudge 1.4s ease-in-out infinite;
  }
  .down .mark svg {
    transform: rotate(180deg);
  }
  .mark.ok {
    background: var(--ok);
    color: #fff;
    animation: none;
  }
  .mark.next {
    animation: none;
  }
  @keyframes nudge {
    50% {
      transform: translateY(-3px);
    }
  }
  .down .mark {
    animation-name: nudge-down;
  }
  @keyframes nudge-down {
    50% {
      transform: translateY(3px);
    }
  }
  .bunny {
    flex: none;
    width: 30px;
    height: 34px;
  }
  @media (prefers-reduced-motion: reduce) {
    .mark {
      animation: none;
    }
  }
</style>
