<script lang="ts">
  import Icon from '../components/Icon.svelte';
  import ItemIcon from '../components/ItemIcon.svelte';
  import Empty from '../components/Empty.svelte';
  import { api, failOf } from '../lib/api';
  import { errorText, t, type Key } from '../lib/i18n';
  import { app } from '../lib/state.svelte';
  import type { Finding, Problem } from '../lib/types';

  const ORDER: Problem[] = ['breached', 'weak', 'reused', 'expired', 'expiring', 'old', 'duplicate', 'no-site'];
  let checked = $state(0);
  let findings = $state<Finding[]>([]);
  let breached = $state<Finding[] | null>(null);
  let leakBusy = $state(false);
  let leakError = $state('');
  let loaded = $state(false);
  let loadError = $state('');

  $effect(() => {
    void app.revision;
    api
      .check()
      .then((r) => {
        checked = r.checked;
        findings = r.findings;
        loaded = true;
      })
      .catch((e) => (loadError = errorText(failOf(e))));
  });

  async function leakCheck() {
    leakBusy = true;
    leakError = '';
    try {
      const r = await api.checkBreached();
      breached = r.findings;
    } catch (e) {
      leakError = errorText(failOf(e));
    }
    leakBusy = false;
  }

  const groups = $derived.by(() => {
    const all = [...findings, ...(breached ?? [])];
    return ORDER.map((p) => ({ problem: p, list: all.filter((f) => f.problem === p) })).filter((g) => g.list.length);
  });
  const total = $derived(groups.reduce((n, g) => n + g.list.length, 0));

  function sitesOf(id: string): string[] {
    return app.items.find((x) => x.id === id)?.sites ?? [];
  }

  function open(id: string) {
    app.page = { kind: 'items' };
    app.filter = { kind: 'all' };
    app.selected = id;
    app.compactPane = 'detail';
  }

  function detailText(f: Finding) {
    const m = f.detail.match(/(\d[\d,]*)/);
    if (f.problem === 'reused' || f.problem === 'duplicate') return '';
    if (f.problem === 'old' && m) return t('time.days', { n: m[1] });
    if (f.problem === 'breached' && m) return `${m[1]}×`;
    return '';
  }
</script>

<div class="pagewrap">
  <header>
    <h1>{t('wt.title')}</h1>
    {#if loaded && checked}
      <p>{t('wt.checked', { n: checked })}{total ? ` · ${t('wt.fix')} ${total}` : ''}</p>
    {/if}
  </header>

  {#if loadError}
    <p class="error-text">{loadError}</p>
  {/if}

  {#if loaded}
    {#if checked}
      <div class="box leak">
        <div class="leaktext">
          <b>{t('wt.leakTitle')}</b>
          {#if leakError}<p class="error-text">{leakError}</p>
          {:else if breached && breached.length === 0}<p>{t('wt.leakNone')}</p>
          {:else}<p>{t('wt.leakBody')}</p>{/if}
        </div>
        <button class="btn" disabled={leakBusy} onclick={leakCheck}>
          {leakBusy ? t('common.working') : breached ? t('common.tryAgain') : t('wt.leakButton')}
        </button>
      </div>
    {/if}

    {#if checked === 0}
      <Empty title={t('list.empty')} />
    {:else if groups.length === 0}
      <Empty title={t('wt.allClear')} />
    {:else}
      {#each groups as g (g.problem)}
        <section id={`wt-${g.problem}`}>
          <h2>{t(`wt.${g.problem}` as Key)} <em>{g.list.length}</em></h2>
          {#each g.list.filter((f) => f.items.length > 1) as f}
            <div class="box">
              {#each f.items as it}
                {@render row(it, '')}
              {/each}
            </div>
          {/each}
          {#if g.list.some((f) => f.items.length === 1)}
            <div class="box">
              {#each g.list.filter((f) => f.items.length === 1) as f}
                {@render row(f.items[0], detailText(f))}
              {/each}
            </div>
          {/if}
        </section>
      {/each}
    {/if}
  {/if}
</div>

{#snippet row(it: Finding['items'][number], extra: string)}
  <button class="row" onclick={() => open(it.id)}>
    <ItemIcon type={it.type} title={it.title} sites={sitesOf(it.id)} size={28} />
    <span class="text"><b>{it.title}</b><span>{it.subtitle ?? ''}</span></span>
    {#if extra}<span class="extra">{extra}</span>{/if}
    <Icon name="chevronRight" size={13} />
  </button>
{/snippet}

<style>
  .pagewrap {
    flex: 1;
    overflow: auto;
    padding: var(--sp-6) var(--sp-6) var(--sp-10);
  }
  .pagewrap > * {
    max-width: 600px;
    margin-left: auto;
    margin-right: auto;
  }
  header {
    margin-bottom: var(--sp-6);
  }
  h1 {
    font-size: var(--text-2xl);
    font-weight: var(--w-semibold);
    line-height: var(--lh-tight);
  }
  header p {
    margin-top: var(--sp-1);
    font-size: var(--text-md);
    color: var(--fg-2);
  }
  .box {
    border-radius: var(--r-xl);
    box-shadow: inset 0 0 0 1px var(--border);
    overflow: hidden;
  }
  .box + .box {
    margin-top: var(--sp-2);
  }
  .leak {
    display: flex;
    gap: var(--sp-4);
    align-items: center;
    padding: var(--sp-3) var(--sp-3) var(--sp-3) var(--sp-4);
    margin-bottom: var(--sp-6);
  }
  .leaktext {
    flex: 1;
    min-width: 0;
  }
  .leaktext b {
    font-weight: var(--w-medium);
  }
  .leaktext p {
    margin-top: 2px;
    font-size: var(--text-sm);
    color: var(--fg-2);
  }
  section {
    margin-bottom: var(--sp-6);
  }
  h2 {
    margin: 0 0 var(--sp-2) var(--sp-1);
    font-size: var(--text-md);
    font-weight: var(--w-semibold);
  }
  h2 em {
    font-style: normal;
    font-weight: var(--w-regular);
    color: var(--fg-2);
  }
  .row {
    position: relative;
    width: 100%;
    height: 48px;
    display: flex;
    align-items: center;
    gap: var(--sp-3);
    padding: 0 var(--sp-3);
    border: 0;
    background: transparent;
    color: var(--fg-3);
    text-align: left;
  }
  .row + .row::before {
    content: '';
    position: absolute;
    top: 0;
    left: 52px;
    right: 0;
    border-top: 1px solid var(--border);
  }
  .row:hover {
    background: var(--bg-hover);
  }
  .text {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    line-height: 1.3;
  }
  .text b {
    font-weight: var(--w-medium);
    color: var(--fg);
  }
  .text span {
    font-size: var(--text-sm);
    color: var(--fg-2);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .extra {
    font-size: var(--text-sm);
    color: var(--fg-2);
  }
</style>
