<script lang="ts">
  import { onMount } from 'svelte';
  import raw from '../assets/symbol.svg?raw';
  import AppIcon from '../components/AppIcon.svelte';
  import Icon from '../components/Icon.svelte';
  import Logo from '../components/Logo.svelte';
  import { api, inTauri, on } from '../lib/api';
  import { t, type Key } from '../lib/i18n';

  type Guide = { mode: 'ext' | 'export' | 'ax'; id: string; kind: string; name: string; icon: string | null };
  type Art =
    | { art: 'row' }
    | { art: 'auth' }
    | { art: 'save' }
    | { art: 'menu'; anchor: 'dots' | 'file'; items: Key[] }
    | { art: 'confirm'; title: string; ok: string }
    | { art: 'format'; format: string }
    | { art: 'store' }
    | { art: 'drop' }
    | { art: 'locked' }
    | { art: 'switch' };
  type Step = Art & { text: string };

  const q = new URLSearchParams(location.search);
  let guide = $state<Guide | null>(
    q.get('guide') ? { mode: q.get('guide') as 'ext' | 'export' | 'ax', id: q.get('id') ?? 'chrome', kind: q.get('kind') ?? 'chromium', name: q.get('name') ?? 'Chrome', icon: null } : null,
  );
  let done = $state(q.get('done') ?? '');
  let current = $state(Number(q.get('step') ?? 0));
  let manual = $state(q.has('step'));
  let hop = $state(0);
  let leaving = $state(false);

  const symbol = raw.replace(/width="[\d.]+" height="[\d.]+"/, 'width="100%" height="100%" aria-hidden="true"').replaceAll('presto-sym', 'buddy-sym');
  const store = $derived(guide?.kind === 'firefox' ? 'Firefox' : 'Chrome');

  const steps = $derived.by((): Step[] => {
    if (!guide) return [];
    const auth: Step = { art: 'auth', text: t('buddy.s.auth') };
    const save: Step = { art: 'save', text: t('buddy.s.save') };
    if (guide.mode === 'ax')
      return [
        { art: 'drop', text: t('buddy.s.axDrag') },
        auth,
        { art: 'switch', text: t('buddy.s.axSwitch') },
      ];
    if (guide.mode === 'ext') {
      const fx = guide.kind === 'firefox';
      return [
        { art: 'store', text: t('buddy.s.store', { store }) },
        { art: 'confirm', title: t('buddy.confirm.title'), ok: fx ? t('buddy.btn.add') : t('buddy.confirm.ok'), text: fx ? t('buddy.s.addFx') : t('buddy.s.addExt') },
      ];
    }
    const key = guide.kind === 'chromium' ? 'chromium' : guide.id;
    const menu = (anchor: 'dots' | 'file', target: Key, text: string): Step => ({ art: 'menu', anchor, items: anchor === 'dots' ? ['buddy.menu.import', target, 'buddy.menu.options'] : ['buddy.menu.new', target, 'buddy.menu.close'], text });
    if (key === 'firefox')
      return [menu('dots', 'buddy.menu.exportPw', t('buddy.s.dots')), { art: 'confirm', title: t('buddy.confirm.export'), ok: t('buddy.btn.export'), text: t('buddy.s.confirmExport') }, auth, save];
    if (key === 'passwords')
      return [{ art: 'locked', text: t('buddy.s.unlock') }, menu('file', 'buddy.menu.exportAll', t('buddy.s.filePasswords')), { art: 'confirm', title: t('buddy.confirm.export'), ok: t('buddy.btn.exportPw'), text: t('buddy.s.confirmPasswords') }, save];
    if (key === '1password')
      return [menu('file', 'buddy.menu.export', t('buddy.s.fileExport')), { art: 'auth', text: t('buddy.s.authApp', { name: guide.name }) }, { art: 'format', format: 'CSV', text: t('buddy.s.format', { format: 'CSV' }) }, save];
    if (key === 'bitwarden')
      return [menu('file', 'buddy.menu.exportVault', t('buddy.s.fileVault')), { art: 'format', format: '.json', text: t('buddy.s.format', { format: '.json' }) }, { art: 'auth', text: t('buddy.s.authApp', { name: guide.name }) }, save];
    return [{ art: 'row', text: t('buddy.s.download') }, auth, save];
  });

  const step = $derived(steps[Math.min(current, steps.length - 1)]);

  $effect(() => {
    if (!guide || done || manual) return;
    const timer = setInterval(() => {
      current = (current + 1) % steps.length;
    }, 4200);
    return () => clearInterval(timer);
  });

  function pick(i: number) {
    manual = true;
    current = i;
  }

  function back() {
    leaving = true;
    setTimeout(() => api.buddyHide(true).catch(() => {}), 220);
  }

  onMount(() => {
    document.documentElement.style.background = 'transparent';
    document.body.style.background = 'transparent';
    if (!inTauri) return;
    const offs: (() => void)[] = [];
    on('buddy', (g: Guide) => {
      guide = g;
      done = '';
      current = 0;
      manual = false;
      leaving = false;
      hop++;
    }).then((f) => offs.push(f));
    on('buddy-step', (i: number) => {
      if (current < i) current = i;
    }).then((f) => offs.push(f));
    on('buddy-done', (p: { text: string }) => {
      done = p.text || t('access.done');
      hop++;
      setTimeout(back, 2200);
    }).then((f) => offs.push(f));
    return () => offs.forEach((f) => f());
  });
</script>

{#snippet target(label: string, primary = false, wide = false)}
  <span class="hit" class:primary class:wide>
    <span class="ring"></span>
    {label}
    <span class="here">{t('buddy.here')}</span>
    <svg class="cursor" width="16" height="20" viewBox="0 0 18 22" aria-hidden="true"><path d="M2 1.5v16.2l4.3-4.1 2.8 6.6 2.9-1.2-2.8-6.5h6z" fill="#111" stroke="#fff" stroke-width="1.4" stroke-linejoin="round" /></svg>
  </span>
{/snippet}

{#if guide}
  <div class="stage" class:leaving>
    {#key hop}
      <div class="bunny" class:jump={!!done}>
        <span class="body">{@html symbol}</span>
        {#if done}<span class="tada">{t('buddy.tada')}</span>{/if}
      </div>
    {/key}

    <section class="card">
      <header data-tauri-drag-region>
        {#if guide.mode === 'ax'}<Logo size={18} />{:else}<AppIcon name={guide.name} icon={guide.icon} size={18} />{/if}
        <b data-tauri-drag-region>{guide.mode === 'ax' ? t('buddy.axTitle') : guide.mode === 'ext' ? t('guide.extTitle', { name: guide.name }) : t('guide.exportTitle', { name: guide.name })}</b>
        <button class="btn quiet icon close" onclick={back} title={t('guide.back')} aria-label={t('guide.back')}><Icon name="x" size={12} stroke={2.2} /></button>
      </header>

      {#if done}
        <div class="finish">
          <p class="ok"><Icon name="check" size={16} stroke={2.4} />{done}</p>
          <p class="sub">{t('buddy.home')}</p>
        </div>
      {:else if step}
        {#if guide.mode === 'ax'}
          <div class="grab" role="button" tabindex="-1" onpointerdown={(e) => (e.preventDefault(), api.buddyDrag().catch(() => {}))}>
            <span class="grab-icon"><Logo size={40} /></span>
            <span class="grab-text"><b>Presto</b><span>{t('buddy.grab')}</span></span>
            <span class="grab-arrow"><Icon name="arrowRight" size={16} stroke={2.2} /></span>
          </div>
        {/if}
        {#key current}
          <div class="art">
            {#if step.art === 'row'}
              <div class="win page">
                <p class="crumb">{t('buddy.page.chrome')}</p>
                <div class="group">
                  <div class="row dim"><span>{t('buddy.row.import')}</span><span class="plain">{t('buddy.row.importBtn')}</span></div>
                  <div class="row"><span>{t('buddy.row.export')}</span>{@render target(t('buddy.row.exportBtn'))}</div>
                </div>
              </div>
            {:else if step.art === 'locked'}
              <div class="win sheet locked">
                <AppIcon name={guide.name} icon={guide.icon} size={28} />
                <p class="ask">{t('buddy.lock.title')}</p>
                {@render target(t('buddy.lock.btn'))}
              </div>
            {:else if step.art === 'drop'}
              <div class="win page">
                <p class="crumb">{t('buddy.ax.pane')}</p>
                <div class="group">
                  {#each [52, 38] as w}
                    <div class="row dim"><span class="app"><span class="blank"></span><span class="bar-line" style="width:{w}px"></span></span><span class="toggle"></span></div>
                  {/each}
                  <div class="row slot">
                    <span class="hit bare wide-slot"><span class="ring"></span><span class="here">{t('buddy.here')}</span></span>
                    <span class="ghost"><Logo size={22} /><svg width="16" height="20" viewBox="0 0 18 22" aria-hidden="true"><path d="M2 1.5v16.2l4.3-4.1 2.8 6.6 2.9-1.2-2.8-6.5h6z" fill="#111" stroke="#fff" stroke-width="1.4" stroke-linejoin="round" /></svg></span>
                  </div>
                </div>
              </div>
            {:else if step.art === 'switch'}
              <div class="win page">
                <p class="crumb">{t('buddy.ax.pane')}</p>
                <div class="group">
                  {#each [52, 38] as w}
                    <div class="row dim"><span class="app"><span class="blank"></span><span class="bar-line" style="width:{w}px"></span></span><span class="toggle"></span></div>
                  {/each}
                  <div class="row">
                    <span class="app"><Logo size={16} />Presto</span>
                    <span class="hit bare"><span class="ring"></span><span class="toggle"></span><span class="here">{t('buddy.here')}</span><svg class="cursor" width="16" height="20" viewBox="0 0 18 22" aria-hidden="true"><path d="M2 1.5v16.2l4.3-4.1 2.8 6.6 2.9-1.2-2.8-6.5h6z" fill="#111" stroke="#fff" stroke-width="1.4" stroke-linejoin="round" /></svg></span>
                  </div>
                </div>
              </div>
            {:else if step.art === 'auth'}
              <div class="win sheet">
                <p class="ask">{t('buddy.auth.title')}</p>
                <div class="field"><span class="lbl">{t('buddy.auth.field')}</span><span class="input">••••••</span></div>
                <div class="buttons"><span class="plain">{t('buddy.save.cancel')}</span>{@render target(t('buddy.auth.ok'), true)}</div>
              </div>
            {:else if step.art === 'save'}
              <div class="win sheet">
                <div class="field"><span class="lbl">{t('buddy.save.where')}</span><span class="input"><Icon name="folder" size={12} />{t('buddy.save.downloads')}</span></div>
                <div class="buttons"><span class="plain">{t('buddy.save.cancel')}</span>{@render target(t('buddy.save.ok'), true)}</div>
              </div>
            {:else if step.art === 'menu'}
              <div class="menuwin" class:right={step.anchor === 'dots'}>
                <div class="bar">
                  {#if step.anchor === 'dots'}<span class="top">···</span>{:else}<span class="top">{t('buddy.menu.file')}</span>{/if}
                </div>
                <div class="menu">
                  {#each step.items as k, i}
                    {#if i === 1}{@render target(t(k), false, true)}{:else}<div class="mi">{t(k)}</div>{/if}
                  {/each}
                </div>
              </div>
            {:else if step.art === 'confirm'}
              <div class="win sheet">
                <p class="ask">{step.title}</p>
                <div class="buttons"><span class="plain">{t('buddy.save.cancel')}</span>{@render target(step.ok, true)}</div>
              </div>
            {:else if step.art === 'format'}
              <div class="win sheet">
                <div class="field"><span class="lbl">{t('buddy.format')}</span><span class="input strong">{step.format}</span></div>
                <div class="buttons"><span class="plain">{t('buddy.save.cancel')}</span>{@render target(t('buddy.btn.export'), true)}</div>
              </div>
            {:else}
              <div class="win storewin">
                <Logo size={30} />
                <span class="name">Presto</span>
                {@render target(t('buddy.store.add', { store }), true)}
              </div>
            {/if}
          </div>
        {/key}
        <ol class="steps">
          {#each steps as s, i}
            <li>
              <button class:on={i === current} class:past={i < current} onclick={() => pick(i)}>
                <span class="n">{i + 1}</span><span class="txt">{s.text}</span>
              </button>
            </li>
          {/each}
        </ol>
        <p class="wait"><span class="pulse"></span>{guide.mode === 'ax' ? t('buddy.waitAx') : guide.mode === 'ext' ? t('guide.waitExt') : t('guide.waitFile')}</p>
      {/if}
    </section>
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
    display: flex;
    flex-direction: column;
    justify-content: flex-end;
    padding: 0 18px 22px;
    animation: rise 420ms var(--ease-out) both;
  }
  .stage.leaving {
    animation: sink 220ms var(--ease) both;
  }
  @keyframes rise {
    from {
      opacity: 0;
      transform: translateY(18px) scale(0.98);
    }
  }
  @keyframes sink {
    to {
      opacity: 0;
      transform: translateY(14px) scale(0.98);
    }
  }

  .bunny {
    position: relative;
    z-index: 0;
    align-self: flex-end;
    width: 64px;
    height: 74px;
    margin: 0 22px -26px 0;
    animation:
      peek 620ms var(--ease-spring) 120ms both,
      bob 3.2s ease-in-out 900ms infinite;
    transform-origin: 50% 100%;
  }
  .bunny .body {
    display: block;
    width: 100%;
    height: 100%;
  }
  .bunny.jump {
    animation: jump 900ms var(--ease-out) both;
  }
  @keyframes peek {
    from {
      transform: translateY(46px) rotate(-6deg);
    }
  }
  @keyframes bob {
    0%,
    100% {
      transform: translateY(0) rotate(0);
    }
    50% {
      transform: translateY(-3px) rotate(-2deg);
    }
  }
  @keyframes jump {
    0% {
      transform: translateY(0);
    }
    35% {
      transform: translateY(-26px) rotate(-8deg);
    }
    60% {
      transform: translateY(-4px) rotate(4deg);
    }
    78% {
      transform: translateY(-10px) rotate(0);
    }
    100% {
      transform: translateY(-6px);
    }
  }
  .tada {
    position: absolute;
    right: 64px;
    top: 4px;
    padding: 4px 10px;
    border-radius: var(--r-full);
    background: var(--bg-panel);
    box-shadow:
      0 0 0 1px var(--border-strong),
      0 4px 12px -4px rgba(0, 0, 0, 0.25);
    color: var(--fg);
    font-size: var(--text-md);
    font-weight: var(--w-bold);
    white-space: nowrap;
    animation: pop 420ms var(--ease-spring) 180ms both;
  }

  .card {
    position: relative;
    z-index: 1;
    display: flex;
    flex-direction: column;
    gap: var(--sp-3);
    padding: var(--sp-3) var(--sp-4) var(--sp-4);
    border-radius: var(--r-2xl);
    background: var(--bg-panel);
    box-shadow:
      0 0 0 1px var(--border-strong),
      0 8px 20px -10px rgba(0, 0, 0, 0.4);
  }
  header {
    display: flex;
    align-items: center;
    gap: var(--sp-2);
    height: 24px;
    cursor: default;
  }
  header b {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: var(--text-sm);
    font-weight: var(--w-semibold);
    color: var(--fg-2);
  }
  .close {
    width: 24px;
    height: 24px;
    margin-right: -6px;
  }

  .art {
    height: 150px;
    display: grid;
    place-items: center start;
    padding: 0 0 0 10px;
    border-radius: var(--r-lg);
    background: var(--bg-sunken);
    overflow: hidden;
    animation: fade-in var(--dur-slow) var(--ease-out);
  }
  .win {
    position: relative;
    width: 232px;
    border-radius: 10px;
    background: var(--bg-elev);
    box-shadow:
      0 0 0 0.5px var(--border-strong),
      0 6px 16px -8px rgba(0, 0, 0, 0.3);
    font-size: 12px;
    color: var(--fg);
  }
  .page {
    padding: 8px;
  }
  .crumb {
    padding: 0 4px 6px;
    font-size: 11px;
    color: var(--fg-2);
  }
  .group {
    border-radius: 8px;
    box-shadow: inset 0 0 0 1px var(--border);
  }
  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--sp-3);
    height: 36px;
    padding: 0 8px 0 10px;
  }
  .row + .row {
    border-top: 1px solid var(--border);
  }
  .row.dim {
    opacity: 0.45;
  }
  .plain,
  .hit {
    position: relative;
    display: inline-flex;
    align-items: center;
    gap: 5px;
    height: 24px;
    padding: 0 10px;
    border-radius: 7px;
    box-shadow: inset 0 0 0 1px var(--border-strong);
    background: var(--bg-elev);
    font-weight: var(--w-medium);
    white-space: nowrap;
  }
  .hit.primary {
    background: var(--primary);
    color: var(--primary-fg);
    box-shadow: none;
  }
  .hit.wide {
    display: flex;
    width: 100%;
    height: 22px;
    padding: 0 8px;
    border-radius: 5px;
    box-shadow: none;
    background: var(--bg-selected);
    color: var(--fg);
  }
  .ring {
    position: absolute;
    inset: -4px;
    border-radius: 10px;
    box-shadow: 0 0 0 2px var(--focus-line);
    animation: ring 1.6s ease-in-out infinite;
  }
  @keyframes ring {
    50% {
      box-shadow: 0 0 0 4px color-mix(in srgb, var(--focus-line) 35%, transparent);
    }
  }
  .here {
    position: absolute;
    left: calc(100% + 22px);
    top: 50%;
    z-index: 3;
    padding: 3px 8px;
    border-radius: 6px;
    background: var(--fg);
    color: var(--bg-panel);
    font-size: 11.5px;
    font-weight: var(--w-bold);
    white-space: nowrap;
    transform: translateY(-50%);
    animation: nudge 1.6s ease-in-out infinite;
  }
  .here::after {
    content: '';
    position: absolute;
    right: 100%;
    top: 50%;
    border: 5px solid transparent;
    border-right-color: var(--fg);
    transform: translateY(-50%);
  }
  .hit.wide .here {
    left: calc(100% + 16px);
  }
  @keyframes nudge {
    50% {
      transform: translate(-3px, -50%);
    }
  }
  .cursor {
    position: absolute;
    left: 70%;
    top: 60%;
    z-index: 2;
    pointer-events: none;
    animation: tap 1.6s ease-in-out infinite;
  }
  .hit.wide .cursor {
    left: 55%;
  }
  @keyframes tap {
    0%,
    100% {
      transform: translate(6px, 6px);
    }
    45% {
      transform: translate(0, 0);
    }
    55% {
      transform: translate(0, 0) scale(0.85);
    }
  }

  .menuwin {
    width: 232px;
    font-size: 12px;
    color: var(--fg);
  }
  .bar {
    display: flex;
    height: 22px;
    align-items: center;
  }
  .menuwin.right .bar {
    justify-content: flex-end;
  }
  .top {
    padding: 1px 8px;
    border-radius: 5px;
    background: var(--bg-selected);
    font-weight: var(--w-semibold);
  }
  .menu {
    width: 100%;
    margin-top: 3px;
    padding: 4px;
    border-radius: 9px;
    background: var(--bg-elev);
    box-shadow:
      0 0 0 0.5px var(--border-strong),
      0 8px 18px -8px rgba(0, 0, 0, 0.35);
  }
  .mi {
    height: 22px;
    display: flex;
    align-items: center;
    padding: 0 8px;
    color: var(--fg-2);
    white-space: nowrap;
  }

  .sheet {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 12px;
  }
  .ask {
    font-weight: var(--w-semibold);
  }
  .field {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .lbl {
    color: var(--fg-2);
  }
  .input {
    flex: 1;
    display: inline-flex;
    align-items: center;
    gap: 5px;
    height: 22px;
    padding: 0 8px;
    border-radius: 6px;
    box-shadow: inset 0 0 0 1px var(--border-strong);
  }
  .input.strong {
    font-weight: var(--w-semibold);
  }
  .buttons {
    display: flex;
    justify-content: flex-end;
    align-items: center;
    gap: 8px;
  }
  .locked {
    width: 200px;
    align-items: center;
    gap: 8px;
  }
  .grab {
    display: flex;
    align-items: center;
    gap: var(--sp-3);
    padding: 10px 14px 10px 10px;
    border-radius: var(--r-lg);
    box-shadow: inset 0 0 0 1.5px var(--border-strong);
    cursor: grab;
    user-select: none;
    -webkit-user-select: none;
  }
  .grab:hover {
    background: var(--bg-hover);
  }
  .grab:active {
    cursor: grabbing;
  }
  .grab-icon {
    display: grid;
    animation: wiggle 2.4s ease-in-out infinite;
  }
  @keyframes wiggle {
    0%,
    70%,
    100% {
      transform: rotate(0);
    }
    78% {
      transform: rotate(-6deg);
    }
    86% {
      transform: rotate(5deg);
    }
  }
  .grab-text {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 1px;
    font-size: var(--text-sm);
    color: var(--fg-2);
  }
  .grab-text b {
    font-size: var(--text-md);
    color: var(--fg);
  }
  .grab-arrow {
    display: grid;
    color: var(--fg-2);
    animation: push 1.4s ease-in-out infinite;
  }
  @keyframes push {
    50% {
      transform: translateX(4px);
    }
  }
  .slot {
    position: relative;
  }
  .wide-slot {
    position: absolute !important;
    inset: 5px 6px;
    border-radius: 6px;
    box-shadow: inset 0 0 0 1.5px var(--focus-line) !important;
    border: 0;
  }
  .wide-slot .ring {
    display: none;
  }
  .wide-slot .here {
    left: calc(100% + 16px);
  }
  .ghost {
    position: absolute;
    left: 40%;
    top: 6px;
    display: flex;
    align-items: flex-end;
    gap: 0;
    animation: carry 2.4s ease-in-out infinite;
  }
  .ghost svg {
    margin: 0 0 -8px -6px;
  }
  @keyframes carry {
    0% {
      transform: translate(-130px, -50px);
      opacity: 0;
    }
    15% {
      opacity: 1;
    }
    60%,
    85% {
      transform: translate(0, 0);
      opacity: 1;
    }
    100% {
      transform: translate(0, 0);
      opacity: 0;
    }
  }
  .app {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    font-weight: var(--w-medium);
  }
  .blank {
    width: 16px;
    height: 16px;
    border-radius: 4px;
    background: var(--bg-selected);
  }
  .bar-line {
    height: 7px;
    border-radius: 4px;
    background: var(--bg-selected);
  }
  .toggle {
    position: relative;
    display: block;
    width: 28px;
    height: 16px;
    border-radius: 8px;
    background: var(--bg-selected);
    box-shadow: inset 0 0 0 1px var(--border);
  }
  .toggle::after {
    content: '';
    position: absolute;
    left: 2px;
    top: 2px;
    width: 12px;
    height: 12px;
    border-radius: 50%;
    background: #fff;
    box-shadow: 0 1px 2px rgba(0, 0, 0, 0.3);
  }
  .hit.bare {
    height: auto;
    padding: 0;
    background: none;
    box-shadow: none;
  }
  .hit.bare .ring {
    inset: -4px;
  }
  .storewin {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 12px;
  }
  .storewin .name {
    flex: 1;
    font-size: 13px;
    font-weight: var(--w-semibold);
  }

  .steps {
    display: flex;
    flex-direction: column;
    gap: 2px;
    margin: 0 calc(var(--sp-2) * -1);
    list-style: none;
  }
  .steps button {
    width: 100%;
    display: flex;
    align-items: flex-start;
    gap: 10px;
    padding: 6px var(--sp-2);
    border: 0;
    border-radius: var(--r-md);
    background: transparent;
    color: var(--fg-2);
    font-size: 13.5px;
    line-height: 1.4;
    text-align: left;
    word-break: keep-all;
    transition:
      background var(--dur) var(--ease),
      color var(--dur) var(--ease);
  }
  .steps button:hover {
    background: var(--bg-hover);
  }
  .steps button.on {
    background: var(--bg-selected);
    color: var(--fg);
    font-weight: var(--w-semibold);
  }
  .steps button.past {
    color: var(--fg-3);
  }
  .n {
    flex: none;
    width: 14px;
    color: var(--fg-3);
    font-variant-numeric: tabular-nums;
    font-weight: var(--w-medium);
  }
  .on .n {
    color: var(--fg);
  }
  .wait {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: var(--text-sm);
    color: var(--fg-2);
  }
  .pulse {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--fg-3);
    animation: breathe 1.6s ease-in-out infinite;
  }
  @keyframes breathe {
    50% {
      opacity: 0.35;
      transform: scale(0.8);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .stage,
    .bunny,
    .bunny.jump,
    .ring,
    .here,
    .cursor,
    .grab-icon,
    .grab-arrow,
    .ghost {
      animation: none;
    }
  }
  .finish {
    padding: var(--sp-2) 0 var(--sp-1);
    animation: fade-in var(--dur-slow) var(--ease-out);
  }
  .ok {
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--ok);
    font-size: 15px;
    font-weight: var(--w-semibold);
  }
  .sub {
    margin-top: 2px;
    font-size: var(--text-sm);
    color: var(--fg-2);
  }
</style>
