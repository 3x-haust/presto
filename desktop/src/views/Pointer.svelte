<script lang="ts">
  import { onMount } from 'svelte';
  import raw from '../assets/symbol.svg?raw';
  import Icon from '../components/Icon.svelte';
  import { api, inTauri, on } from '../lib/api';
  import { lang, t } from '../lib/i18n';

  type Start = { mode: 'ext' | 'export'; name: string };
  type View = { show: boolean; key: 'press' | 'menu' | 'save' | 'auth' | 'unlock'; label: string | null; labels: string[]; aimed: boolean; up: boolean; side?: 'up' | 'down' | 'left' | 'right'; trusted: boolean; more: boolean };

  const q = new URLSearchParams(location.search);
  let start = $state<Start>({ mode: (q.get('guide') as Start['mode']) ?? 'export', name: q.get('name') ?? 'Chrome' });
  let view = $state<View | null>(
    q.get('key')
      ? { show: true, key: q.get('key') as View['key'], label: q.get('label'), labels: (q.get('labels') ?? '').split(','), aimed: q.get('aimed') === '1', up: q.get('up') !== '0', side: (q.get('side') as View['side']) ?? undefined, trusted: true, more: q.get('more') === '1' }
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

  const name = $derived((view?.label ?? view?.labels[lang === 'ko' ? 0 : 1] ?? view?.labels[0] ?? '').replace(/(\.\.\.|…)$/, ''));

  const title = $derived.by(() => {
    if (done) return done;
    if (!view) return '';
    if (view.key === 'auth') return t('pointer.auth');
    if (view.key === 'unlock') return t('pointer.unlock');
    if (lang === 'ko') return `${view.key === 'menu' ? '메뉴 막대에서 ' : ''}「${name}」${object(name)} 누르세요`;
    return `${view.key === 'menu' ? 'In the menu bar, click ' : 'Click '}${name}`;
  });

  const then = $derived(done ? t('buddy.home') : view?.key === 'unlock' ? t('pointer.unlockHow', { name }) : view?.key === 'save' ? t('pointer.keepDownloads') : start.mode === 'ext' ? t('pointer.waitExt') : t('pointer.waitFile'));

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
  <div class="stage {done ? 'up' : (view?.side ?? (view?.up === false ? 'down' : 'up'))}" class:hidden={!done && !view?.show}>
    <div class="bubble">
      {#if !done && view?.aimed}<svg class="tail" width="24" height="11" viewBox="0 0 24 11" aria-hidden="true"><path class="fill" d="M0 11 C7 11 9 1.5 12 1.5 C15 1.5 17 11 24 11 Z" /><path class="edge" d="M0 10.5 C7 10.5 9 1 12 1 C15 1 17 10.5 24 10.5" /></svg>{/if}
      <span class="face" class:hop={!!done}>
        <span class="bunny">{@html symbol}</span>
        {#if done}<span class="badge"><Icon name="check" size={10} stroke={3} /></span>{/if}
      </span>
      {#key title}
        <span class="words">
          <span class="title">{title}</span>
          {#if then}<span class="then">{then}</span>{/if}
        </span>
      {/key}
      {#if !done && view?.more}
        <button class="next" onclick={() => api.pointerNext().catch(() => {})} title={t('common.next')} aria-label={t('common.next')}><Icon name="arrowRight" size={15} stroke={2.4} /></button>
      {/if}
      <button class="close" onclick={close} title={t('guide.back')} aria-label={t('guide.back')}><Icon name="x" size={11} stroke={2.6} /></button>
    </div>
  </div>
{/if}

<style>
  :global(html),
  :global(body),
  :global(#app) {
    background: transparent !important;
    overflow: hidden;
  }
  .stage {
    position: fixed;
    inset: 0;
    transition: opacity var(--dur) var(--ease);
    cursor: default;
    user-select: none;
    -webkit-user-select: none;
  }
  .stage.hidden {
    opacity: 0;
  }
  .bubble {
    position: absolute;
    left: 4px;
    right: 4px;
    top: 13px;
    height: 62px;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0 10px 0 9px;
    border-radius: var(--r-full);
    background: var(--bg-panel);
    box-shadow:
      0 0 0 1px var(--border-strong),
      0 3px 8px -3px rgba(0, 0, 0, 0.25);
    color: var(--fg);
    animation: pop 360ms var(--ease-spring) both;
  }
  .down .bubble {
    top: 9px;
  }
  .left .bubble,
  .right .bubble {
    top: 11px;
  }
  .left .bubble {
    left: 12px;
  }
  .right .bubble {
    right: 12px;
  }
  .tail {
    position: absolute;
    left: 19px;
    top: -10px;
    overflow: visible;
  }
  .tail .fill {
    fill: var(--bg-panel);
  }
  .tail .edge {
    fill: none;
    stroke: var(--border-strong);
    stroke-width: 1;
  }
  .down .tail {
    top: auto;
    bottom: -10px;
    transform: scaleY(-1);
  }
  .left .tail,
  .right .tail {
    top: 25.5px;
  }
  .left .tail {
    left: -17px;
    transform: rotate(-90deg);
  }
  .right .tail {
    left: auto;
    right: -17px;
    transform: rotate(90deg);
  }
  .face {
    position: relative;
    flex: none;
    display: grid;
    place-items: center;
    width: 44px;
    height: 44px;
    border-radius: 50%;
    background: var(--bg-sunken);
  }
  .bunny {
    display: block;
    width: 32px;
    height: 36px;
    margin-top: -4px;
    transform-origin: 50% 90%;
    animation: bob 2.6s ease-in-out infinite;
  }
  .hop .bunny {
    animation: hop 700ms var(--ease-out) both;
  }
  .badge {
    position: absolute;
    right: -2px;
    bottom: -2px;
    display: grid;
    place-items: center;
    width: 18px;
    height: 18px;
    border-radius: 50%;
    background: var(--ok);
    color: #fff;
    box-shadow: 0 0 0 2px var(--bg-panel);
    animation: pop 360ms var(--ease-spring) 200ms both;
  }
  @keyframes swap {
    from {
      opacity: 0;
      transform: translateY(4px);
    }
  }
  @keyframes bob {
    0%,
    100% {
      transform: rotate(0) translateY(0);
    }
    30% {
      transform: rotate(-6deg) translateY(-1px);
    }
    60% {
      transform: rotate(4deg) translateY(0);
    }
  }
  @keyframes hop {
    40% {
      transform: translateY(-9px) rotate(-8deg);
    }
    70% {
      transform: translateY(1px) rotate(3deg);
    }
  }
  .words {
    animation: swap 260ms var(--ease-out) both;
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 1px;
  }
  .title {
    font-size: 13.5px;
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
  .close,
  .next {
    flex: none;
    display: grid;
    place-items: center;
    padding: 0;
    border: 0;
    border-radius: 50%;
  }
  .close {
    align-self: flex-start;
    margin-top: 9px;
    width: 20px;
    height: 20px;
    background: var(--bg-selected);
    color: var(--fg-2);
  }
  .close:hover {
    color: var(--fg);
  }
  .next {
    width: 32px;
    height: 32px;
    background: var(--fg);
    color: var(--bg-panel);
  }
  @media (prefers-reduced-motion: reduce) {
    .bubble,
    .bunny,
    .badge {
      animation: none;
    }
  }
</style>
