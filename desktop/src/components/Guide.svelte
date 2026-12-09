<script lang="ts">
  import AppIcon from './AppIcon.svelte';
  import Icon from './Icon.svelte';
  import Logo from './Logo.svelte';
  import { inTauri, type Browser } from '../lib/api';
  import { has, t, type Key } from '../lib/i18n';

  let { target, mode, done = '', onback }: { target: Browser; mode: 'ext' | 'export'; done?: string; onback: () => void } = $props();

  const fakeChrome = !inTauri && new URLSearchParams(location.search).get('chrome') !== '0';
  const store = $derived(target.kind === 'firefox' ? 'Firefox' : 'Chrome');
  const steps = $derived.by(() => {
    if (mode === 'ext') return t('guide.extStep', { store });
    const k = `guide.export.${target.kind === 'chromium' ? 'chromium' : target.id}`;
    return has(k) ? t(k as Key) : t('guide.export.chromium');
  });
</script>

<div class="guide glow">
  <div class="drag bar"></div>
  {#if fakeChrome}<div class="lights" aria-hidden="true"><i></i><i></i><i></i></div>{/if}
  <div class="body">
    <div class="pair" class:flip={mode === 'export'}>
      <span class="a"><Logo size={56} /></span>
      <span class="flow" class:done={!!done}><i></i><i></i><i></i></span>
      <span class="b"><AppIcon name={target.name} icon={target.icon} size={56} /></span>
    </div>
    <h1>{mode === 'ext' ? t('guide.extTitle', { name: target.name }) : t('guide.exportTitle', { name: target.name })}</h1>
    <p>{steps}</p>
    <div class="status" class:ok={!!done}>
      {#if done}
        <Icon name="check" size={15} stroke={2.4} />{done}
      {:else}
        <span class="pulse"></span>{mode === 'ext' ? t('guide.waitExt') : t('guide.waitFile')}
      {/if}
    </div>
  </div>
  <button class="btn quiet back" onclick={onback}><Icon name="chevronLeft" size={14} />{t('guide.back')}</button>
</div>

<style>
  .guide {
    position: relative;
    height: 100%;
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }
  .bar {
    height: 40px;
    flex: none;
  }
  .lights {
    position: absolute;
    top: 16px;
    left: 14px;
    display: flex;
    gap: 8px;
  }
  .lights i {
    width: 12px;
    height: 12px;
    border-radius: 50%;
    background: #ff5f57;
  }
  .lights i:nth-child(2) {
    background: #febc2e;
  }
  .lights i:nth-child(3) {
    background: #28c840;
  }
  .body {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--sp-3);
    padding: 0 var(--sp-8);
    text-align: center;
    animation: step-in 420ms var(--ease-out) both;
  }
  @keyframes step-in {
    from {
      opacity: 0;
      transform: translateY(6px);
    }
  }
  .pair {
    display: flex;
    align-items: center;
    gap: var(--sp-3);
    margin-bottom: var(--sp-3);
  }
  .pair.flip {
    flex-direction: row-reverse;
  }
  .a,
  .b {
    filter: drop-shadow(0 10px 18px rgba(0, 0, 0, 0.25));
  }
  .flow {
    display: flex;
    gap: 5px;
  }
  .flip .flow {
    flex-direction: row-reverse;
  }
  .flow i {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--fg-3);
    animation: hop 1.2s var(--ease) infinite;
  }
  .flow i:nth-child(2) {
    animation-delay: 0.15s;
  }
  .flow i:nth-child(3) {
    animation-delay: 0.3s;
  }
  .flow.done i {
    background: var(--ok);
    animation: none;
  }
  @keyframes hop {
    0%,
    60%,
    100% {
      opacity: 0.35;
    }
    30% {
      opacity: 1;
    }
  }
  h1 {
    font-family: var(--font-display);
    font-size: 21px;
    font-weight: var(--w-bold);
    letter-spacing: var(--tracking-display);
    line-height: var(--lh-tight);
  }
  p {
    color: var(--fg-2);
    font-size: 14.5px;
    line-height: 1.55;
    text-wrap: pretty;
    word-break: keep-all;
  }
  .status {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    margin-top: var(--sp-3);
    padding: 8px 14px;
    border-radius: var(--r-full);
    background: var(--bg-sunken);
    color: var(--fg-2);
    font-size: var(--text-sm);
    font-weight: var(--w-medium);
  }
  .status.ok {
    color: var(--ok);
  }
  .pulse {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--focus-line);
    animation: beat 1.4s ease-in-out infinite;
  }
  @keyframes beat {
    50% {
      transform: scale(0.6);
      opacity: 0.5;
    }
  }
  .back {
    align-self: center;
    margin-bottom: var(--sp-5);
  }
</style>
