<script lang="ts">
  import Icon from './Icon.svelte';
  import Segmented from './Segmented.svelte';
  import Switch from './Switch.svelte';
  import Strength from './Strength.svelte';
  import { api, failOf } from '../lib/api';
  import { errorText, t } from '../lib/i18n';
  import { app, copyValue } from '../lib/state.svelte';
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
  <div class="box out">
    <div class="value mono selectable" aria-live="polite">
      {#each Array.from(value) as ch, i (i + ch + spin)}<span class:d={/\d/.test(ch)} class:s={/[^A-Za-z0-9]/.test(ch)}>{ch}</span>{/each}
    </div>
    <div class="outbar">
      <Strength {score} />
      <span class="spacer"></span>
      <button class="btn quiet icon" onclick={() => (spin++, make())} title={t('gen.again')} aria-label={t('gen.again')}><Icon name="refresh" /></button>
      {#if onuse}
        <button class="btn" onclick={() => copyValue(value, true, 'gen')}>{app.copied === 'gen' ? t('common.copied') : t('common.copy')}</button>
        <button class="btn primary" onclick={() => onuse(value)}>{t('gen.use')}</button>
      {:else}
        <button class="btn primary" onclick={() => copyValue(value, true, 'gen')}>{app.copied === 'gen' ? t('common.copied') : t('common.copy')}</button>
      {/if}
    </div>
  </div>
  {#if error}<p class="error-text">{error}</p>{/if}

  <div class="box opts">
    <div class="opt">
      <span>{t('gen.kind')}</span>
      <Segmented
        size="sm"
        options={[
          { value: 'password', label: t('gen.password') },
          { value: 'passphrase', label: t('gen.passphrase') },
        ]}
        bind:value={o.mode}
      />
    </div>
    {#if o.mode === 'password'}
      <label class="opt">
        <span>{t('gen.length')}</span>
        <input type="range" min="8" max="64" bind:value={o.length} />
        <b>{o.length}</b>
      </label>
      {#each [['upper', t('gen.upper')], ['lower', t('gen.lower')], ['digits', t('gen.digits')], ['symbols', t('gen.symbols')]] as [k, label]}
        <div class="opt">
          <span class="mono">{label}</span>
          <Switch bind:checked={o[k as 'upper']} {label} />
        </div>
      {/each}
      {#if !compact}
        <label class="opt" class:off={!o.digits}>
          <span>{t('gen.minDigits', { n: o.minDigits })}</span>
          <input type="range" min="0" max="8" bind:value={o.minDigits} disabled={!o.digits} />
        </label>
        <label class="opt" class:off={!o.symbols}>
          <span>{t('gen.minSymbols', { n: o.minSymbols })}</span>
          <input type="range" min="0" max="8" bind:value={o.minSymbols} disabled={!o.symbols} />
        </label>
      {/if}
      <div class="opt"><span>{t('gen.lookAlikes')}</span><Switch bind:checked={o.avoidLookAlikes} label={t('gen.lookAlikes')} /></div>
    {:else}
      <label class="opt">
        <span>{t('gen.words')}</span>
        <input type="range" min="3" max="10" bind:value={o.words} />
        <b>{o.words}</b>
      </label>
      <label class="opt">
        <span>{t('gen.separator')}</span>
        <input class="input sep mono" maxlength="3" bind:value={o.separator} />
      </label>
      <div class="opt"><span>{t('gen.capitalize')}</span><Switch bind:checked={o.capitalize} label={t('gen.capitalize')} /></div>
      <div class="opt"><span>{t('gen.number')}</span><Switch bind:checked={o.number} label={t('gen.number')} /></div>
    {/if}
  </div>
</div>

<style>
  .gen {
    display: flex;
    flex-direction: column;
    gap: var(--sp-4);
  }
  .box {
    border-radius: var(--r-xl);
    box-shadow: inset 0 0 0 1px var(--border);
  }
  .out {
    padding: var(--sp-4);
  }
  .value {
    min-height: 28px;
    font-size: 20px;
    line-height: 28px;
    word-break: break-all;
    color: var(--fg);
  }
  .value .d {
    color: var(--pw-digit);
  }
  .value .s {
    color: var(--pw-symbol);
  }
  .compact .value {
    font-size: var(--text-lg);
    line-height: 22px;
  }
  .outbar {
    display: flex;
    align-items: center;
    gap: var(--sp-2);
    margin-top: var(--sp-4);
    flex-wrap: wrap;
  }
  .spacer {
    flex: 1;
  }
  .opt {
    position: relative;
    min-height: 44px;
    display: flex;
    align-items: center;
    gap: var(--sp-3);
    padding: 0 var(--sp-4);
    color: var(--fg);
  }
  .opt + .opt::before {
    content: '';
    position: absolute;
    top: 0;
    left: var(--sp-4);
    right: 0;
    border-top: 1px solid var(--border);
  }
  .opt > span {
    flex: 1;
    min-width: 0;
  }
  .opt.off > span {
    color: var(--fg-3);
  }
  .opt input[type='range'] {
    flex: none;
    width: min(220px, 45%);
    height: 4px;
    margin: 0;
    border-radius: var(--r-full);
    background: var(--border-strong);
    -webkit-appearance: none;
    appearance: none;
    outline: none;
  }
  .opt input[type='range']:disabled {
    opacity: 0.4;
  }
  .opt input[type='range']::-webkit-slider-thumb {
    width: 16px;
    height: 16px;
    border-radius: 50%;
    background: #fff;
    box-shadow:
      0 0 0 0.5px rgba(0, 0, 0, 0.25),
      0 1px 2px rgba(0, 0, 0, 0.2);
    -webkit-appearance: none;
    appearance: none;
  }
  .opt input[type='range']:focus-visible::-webkit-slider-thumb {
    box-shadow: var(--focus-ring);
  }
  .opt b {
    min-width: 20px;
    text-align: right;
    font-weight: var(--w-medium);
    font-variant-numeric: tabular-nums;
  }
  .sep {
    width: 56px;
    height: var(--size-control);
    text-align: center;
  }
</style>
