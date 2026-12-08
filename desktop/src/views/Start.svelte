<script lang="ts">
  import { onMount } from 'svelte';
  import Icon from '../components/Icon.svelte';
  import { api } from '../lib/api';
  import { t, type Key } from '../lib/i18n';
  import { app, refreshBrowser, refreshStatus, remember, startSteps, toastError } from '../lib/state.svelte';

  const steps = $derived(startSteps());
  const done = $derived(steps.filter((s) => s.done).length);
  const next = $derived(steps.find((s) => !s.done)?.key ?? null);
  let checking = $state(false);

  onMount(() => {
    refreshBrowser();
  });

  async function check() {
    checking = true;
    await refreshBrowser();
    setTimeout(() => (checking = false), 300);
  }

  async function touch() {
    try {
      app.status = await api.enableBiometric(t('bio.enableReason'));
    } catch (e) {
      toastError(e);
      await refreshStatus();
    }
  }

  function act(key: string) {
    if (key === 'import') app.sheet = { name: 'import' };
    else if (key === 'ext') check();
    else if (key === 'touch') touch();
  }

  function body(key: string, isDone: boolean): string {
    if (!isDone) return t(`start.${key}Body` as Key);
    if (key === 'import') return t('start.importDone', { n: app.items.length });
    return t(`start.${key}Done` as Key);
  }

  const button: Record<string, Key> = { import: 'set.import', ext: 'start.extButton', touch: 'start.touchButton' };
</script>

<section class="start">
  <header>
    <div>
      <h2>{t('start.title')}</h2>
      <p>{t('start.progress', { n: done, total: steps.length })}</p>
    </div>
    <button class="btn quiet hide" onclick={() => remember('startHidden', true)}>{t('start.hide')}</button>
  </header>
  <ol class="group">
    {#each steps as s, i (s.key)}
      <li class:done={s.done} class:next={next === s.key}>
        <span class="mark">
          {#if s.done}<Icon name="circleCheck" size={20} />{:else}<span class="num">{i + 1}</span>{/if}
        </span>
        <span class="text">
          <b>{t(`start.${s.key}` as Key)}</b>
          <span>{body(s.key, s.done)}</span>
        </span>
        {#if !s.done}
          <button class="btn" class:primary={next === s.key && s.key !== 'ext'} disabled={s.key === 'ext' && checking} onclick={() => act(s.key)}>{t(button[s.key])}</button>
        {/if}
      </li>
    {/each}
  </ol>
</section>

<style>
  .start {
    max-width: 520px;
    margin: 0 auto;
    padding-top: 12vh;
    display: flex;
    flex-direction: column;
    gap: var(--sp-3);
    animation: fade-in var(--dur-slow) var(--ease-out);
  }
  header {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: var(--sp-3);
    padding: 0 var(--sp-1);
  }
  h2 {
    font-size: var(--text-2xl);
    font-weight: var(--w-semibold);
    letter-spacing: var(--tracking-tight);
    line-height: var(--lh-tight);
  }
  header p {
    margin-top: 3px;
    font-size: var(--text-sm);
    color: var(--fg-2);
  }
  .hide {
    height: 24px;
    font-size: var(--text-sm);
    color: var(--fg-3);
  }
  ol {
    margin: 0;
    padding: 0;
    list-style: none;
    overflow: hidden;
    border-radius: var(--r-xl);
    background: var(--bg-group);
  }
  li {
    position: relative;
    display: flex;
    align-items: center;
    gap: var(--sp-3);
    min-height: 60px;
    padding: var(--sp-3) var(--sp-4);
  }
  li + li::before {
    content: '';
    position: absolute;
    top: 0;
    left: 52px;
    right: 0;
    border-top: 1px solid var(--border);
  }
  .mark {
    flex: none;
    width: 22px;
    height: 22px;
    display: grid;
    place-items: center;
    color: var(--accent-press);
    --icon-on: var(--forest);
  }
  .num {
    width: 20px;
    height: 20px;
    display: grid;
    place-items: center;
    border-radius: var(--r-full);
    box-shadow: inset 0 0 0 1.5px var(--border-strong);
    color: var(--fg-2);
    font-size: var(--text-xs);
    font-weight: var(--w-semibold);
  }
  .next .num {
    box-shadow: inset 0 0 0 1.5px var(--fg-2);
    color: var(--fg);
  }
  .text {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 1px;
  }
  .text b {
    font-weight: var(--w-semibold);
  }
  .text span {
    font-size: var(--text-sm);
    color: var(--fg-2);
  }
  .done .text b {
    color: var(--fg-2);
    font-weight: var(--w-medium);
  }
  .done .text span {
    color: var(--fg-3);
  }
  li .btn {
    flex: none;
  }
</style>
