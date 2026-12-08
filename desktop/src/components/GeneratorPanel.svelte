<script lang="ts">
  import Icon from './Icon.svelte';
  import Segmented from './Segmented.svelte';
  import Switch from './Switch.svelte';
  import Strength from './Strength.svelte';
  import { api, failOf } from '../lib/api';
  import { errorText, t } from '../lib/i18n';
  import { copyValue } from '../lib/state.svelte';
  import type { GenOptions } from '../lib/types';

  let { onuse, compact = false }: { onuse?: (v: string) => void; compact?: boolean } = $props();

  const saved = (() => {
    try {
      return JSON.parse(localStorage.getItem('presto.gen') ?? 'null');
    } catch {
      return null;
    }
  })();
  let o = $state<GenOptions>({
    mode: 'password',
    length: 20,
    upper: true,
    lower: true,
    digits: true,
    symbols: true,
    minDigits: 1,
    minSymbols: 1,
    avoidLookAlikes: true,
    words: 4,
    separator: '-',
    capitalize: true,
    number: false,
    ...(saved ?? {}),
  });
  let value = $state('');
  let score = $state(0);
  let error = $state('');
  let spin = $state(0);

  async function make() {
    error = '';
    if (o.mode === 'password' && !o.upper && !o.lower && !o.digits && !o.symbols) {
      error = t('gen.pickOne');
      return;
    }
    try {
      const r = await api.generate($state.snapshot(o));
      value = r.value;
      score = r.strength;
      localStorage.setItem('presto.gen', JSON.stringify($state.snapshot(o)));
    } catch (e) {
      error = errorText(failOf(e));
    }
  }

  $effect(() => {
    JSON.stringify(o);
    make();
  });
</script>

<div class="gen" class:compact>
  <div class="out">
    <div class="value mono selectable" aria-live="polite">
      {#each Array.from(value) as ch, i (i + ch + spin)}<span class:d={/\d/.test(ch)} class:s={/[^A-Za-z0-9]/.test(ch)}>{ch}</span>{/each}
    </div>
    <div class="outbar">
      <Strength {score} />
      <span class="spacer"></span>
      <button class="btn quiet icon" onclick={() => (spin++, make())} title={t('gen.again')} aria-label={t('gen.again')}><Icon name="refresh" /></button>
      <button class="btn" onclick={() => copyValue(value, true)}><Icon name="copy" />{t('common.copy')}</button>
      {#if onuse}<button class="btn primary" onclick={() => onuse(value)}>{t('gen.use')}</button>{/if}
    </div>
  </div>
  {#if error}<p class="error-text">{error}</p>{/if}

  <Segmented
    options={[
      { value: 'password', label: t('gen.password') },
      { value: 'passphrase', label: t('gen.passphrase') },
    ]}
    bind:value={o.mode}
  />

  {#if o.mode === 'password'}
    <label class="slider">
      <span>{t('gen.length')}</span>
      <input type="range" min="8" max="64" bind:value={o.length} style="--p:{((o.length - 8) / 56) * 100}%" />
      <b>{o.length}</b>
    </label>
    <div class="sets">
      {#each [['upper', t('gen.upper')], ['lower', t('gen.lower')], ['digits', t('gen.digits')], ['symbols', t('gen.symbols')]] as [k, label]}
        <button class="set mono" class:on={o[k as 'upper']} onclick={() => (o[k as 'upper'] = !o[k as 'upper'])} aria-pressed={o[k as 'upper']}>
          {#if o[k as 'upper']}<Icon name="check" size={12} stroke={2.4} />{/if}{label}
        </button>
      {/each}
    </div>
    {#if !compact}
      <label class="slider">
        <span>{t('gen.minDigits', { n: o.minDigits })}</span>
        <input type="range" min="0" max="8" bind:value={o.minDigits} disabled={!o.digits} style="--p:{(o.minDigits / 8) * 100}%" />
      </label>
      <label class="slider">
        <span>{t('gen.minSymbols', { n: o.minSymbols })}</span>
        <input type="range" min="0" max="8" bind:value={o.minSymbols} disabled={!o.symbols} style="--p:{(o.minSymbols / 8) * 100}%" />
      </label>
    {/if}
    <label class="toggle"><span>{t('gen.lookAlikes')}</span><Switch bind:checked={o.avoidLookAlikes} label={t('gen.lookAlikes')} /></label>
  {:else}
    <label class="slider">
      <span>{t('gen.words')}</span>
      <input type="range" min="3" max="10" bind:value={o.words} style="--p:{((o.words - 3) / 7) * 100}%" />
      <b>{o.words}</b>
    </label>
    <label class="slider">
      <span>{t('gen.separator')}</span>
      <input class="input sep mono" maxlength="3" bind:value={o.separator} />
    </label>
    <label class="toggle"><span>{t('gen.capitalize')}</span><Switch bind:checked={o.capitalize} label={t('gen.capitalize')} /></label>
    <label class="toggle"><span>{t('gen.number')}</span><Switch bind:checked={o.number} label={t('gen.number')} /></label>
  {/if}
</div>

<style>
  .gen {
    display: flex;
    flex-direction: column;
    gap: var(--sp-4);
  }
  .out {
    padding: var(--sp-3) var(--sp-4);
    border-radius: var(--r-xl);
    background: var(--bg);
    box-shadow: inset 0 0 0 1px var(--border);
  }
  .value {
    min-height: 48px;
    font-size: var(--text-xl);
    line-height: 1.35;
    word-break: break-all;
    color: var(--fg);
  }
  .compact .value {
    min-height: 44px;
    font-size: var(--text-lg);
  }
  .value span {
    display: inline-block;
    animation: pop var(--dur) var(--ease-out) both;
  }
  .value .d {
    color: var(--accent-text);
  }
  .value .s {
    color: var(--hue-orange);
  }
  .outbar {
    display: flex;
    align-items: center;
    gap: var(--sp-2);
    margin-top: var(--sp-3);
    flex-wrap: wrap;
  }
  .spacer {
    flex: 1;
  }
  .slider {
    display: flex;
    align-items: center;
    gap: var(--sp-3);
    color: var(--fg);
  }
  .slider span {
    min-width: 120px;
  }
  .slider input[type='range'] {
    flex: 1;
    height: 4px;
    margin: 0;
    border-radius: var(--r-full);
    background: linear-gradient(to right, var(--accent) var(--p, 0%), var(--border-strong) var(--p, 0%));
    -webkit-appearance: none;
    appearance: none;
    outline: none;
  }
  .slider input[type='range']:disabled {
    opacity: 0.4;
  }
  .slider input[type='range']::-webkit-slider-thumb {
    width: 16px;
    height: 16px;
    border-radius: 50%;
    background: #fff;
    box-shadow:
      0 0 0 0.5px rgba(0, 0, 0, 0.2),
      0 1px 3px rgba(0, 0, 0, 0.25);
    -webkit-appearance: none;
    appearance: none;
  }
  .slider input[type='range']:focus-visible::-webkit-slider-thumb {
    box-shadow: var(--focus-ring);
  }
  .slider b {
    min-width: 24px;
    text-align: right;
    font-variant-numeric: tabular-nums;
  }
  .sep {
    width: 64px;
    height: var(--size-control);
    text-align: center;
  }
  .sets {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: var(--sp-2);
  }
  .set {
    height: var(--size-control);
    display: flex;
    align-items: center;
    justify-content: center;
    gap: var(--sp-1);
    border: 1px solid var(--border-strong);
    border-radius: var(--r-md);
    background: transparent;
    color: var(--fg-2);
    font-size: var(--text-sm);
    transition: all var(--dur-fast) var(--ease);
  }
  .set.on {
    border-color: transparent;
    background: var(--accent-soft);
    color: var(--accent-text);
    font-weight: var(--w-semibold);
  }
  .toggle {
    display: flex;
    align-items: center;
    justify-content: space-between;
    color: var(--fg);
  }
</style>
