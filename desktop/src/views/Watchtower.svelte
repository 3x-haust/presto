<script lang="ts">
  import Icon from '../components/Icon.svelte';
  import ItemIcon from '../components/ItemIcon.svelte';
  import Empty from '../components/Empty.svelte';
  import { api, failOf } from '../lib/api';
  import { errorText, t, type Key } from '../lib/i18n';
  import { app, toastError } from '../lib/state.svelte';
  import type { Finding, Problem } from '../lib/types';

  const ORDER: Problem[] = ['breached', 'weak', 'reused', 'expired', 'expiring', 'old', 'duplicate', 'no-site'];
  const TONE: Record<Problem, string> = {
    breached: 'danger',
    weak: 'danger',
    reused: 'danger',
    expired: 'danger',
    expiring: 'warn',
    old: 'warn',
    duplicate: 'warn',
    'no-site': 'muted',
  };
  const ICON: Record<Problem, string> = {
    breached: 'leak',
    weak: 'key',
    reused: 'copy',
    expired: 'clock',
    expiring: 'clock',
    old: 'history',
    duplicate: 'users',
    'no-site': 'globe',
  };

  let checked = $state(0);
  let findings = $state<Finding[]>([]);
  let breached = $state<Finding[] | null>(null);
  let leakBusy = $state(false);
  let leakError = $state('');
  let loaded = $state(false);

  $effect(() => {
    void app.revision;
    api
      .check()
      .then((r) => {
        checked = r.checked;
        findings = r.findings;
        loaded = true;
      })
      .catch(toastError);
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
    <p class="muted">{t('wt.body')}</p>
  </header>

  {#if loaded}
    <div class="card summary">
      <div class="big" class:clear={total === 0}>
        <span class="num">{total}</span>
        <span class="lbl">{t('wt.fix')}</span>
        <span class="faint small">{t('wt.checked', { n: checked })}</span>
      </div>
      {#if groups.length}
        <div class="cats">
          {#each groups as g}
            <a class="cat" href={`#wt-${g.problem}`}>
              <span class="dot {TONE[g.problem]}"></span>
              <span class="lbl">{t(`wt.${g.problem}` as Key)}</span>
              <span class="count">{g.list.length}</span>
            </a>
          {/each}
        </div>
      {/if}
    </div>

    <div class="card leak">
      <span class="badge"><Icon name="shieldAlert" size={20} /></span>
      <div class="leaktext">
        <b>{t('wt.leakTitle')}</b>
        <p>{t('wt.leakBody')}</p>
        {#if leakError}<p class="error-text">{leakError}</p>{/if}
        {#if breached && breached.length === 0}<p class="okline"><Icon name="check" size={14} stroke={2.2} />{t('wt.leakNone')}</p>{/if}
      </div>
      <button class="btn" disabled={leakBusy} onclick={leakCheck}>
        {#if leakBusy}<span class="spinner"></span>{/if}{breached ? t('common.tryAgain') : t('wt.leakButton')}
      </button>
    </div>

    {#if checked === 0}
      <Empty icon="shield" tone="muted" title={t('wt.allClear')} body={t('wt.empty')} />
    {:else if groups.length === 0}
      <Empty icon="shieldCheck" tone="ok" title={t('wt.allClear')} body={t('wt.allClearBody', { n: checked })} />
    {:else}
      {#each groups as g (g.problem)}
        <section id={`wt-${g.problem}`}>
          <div class="ghead">
            <span class="gicon {TONE[g.problem]}"><Icon name={ICON[g.problem]} size={16} /></span>
            <div>
              <h2>{t(`wt.${g.problem}` as Key)} <em>{g.list.length}</em></h2>
              <p class="faint">{t(`wt.${g.problem}Hint` as Key)}</p>
            </div>
          </div>
          <div class="card rows">
            {#each g.list as f}
              {#if f.items.length > 1}
                <div class="cluster">
                  {#each f.items as it}
                    <button class="row" onclick={() => open(it.id)}>
                      <ItemIcon type={it.type} title={it.title} sites={sitesOf(it.id)} size={28} />
                      <span class="text"><b>{it.title}</b><span class="faint">{it.subtitle ?? ''}</span></span>
                      <Icon name="chevronRight" size={14} />
                    </button>
                  {/each}
                </div>
              {:else}
                {#each f.items as it}
                  <button class="row" onclick={() => open(it.id)}>
                    <ItemIcon type={it.type} title={it.title} sites={sitesOf(it.id)} size={28} />
                    <span class="text"><b>{it.title}</b><span class="faint">{it.subtitle ?? ''}</span></span>
                    <span class="faint small">{detailText(f)}</span>
                    <Icon name="chevronRight" size={14} />
                  </button>
                {/each}
              {/if}
            {/each}
          </div>
        </section>
      {/each}
    {/if}
  {/if}
</div>

<style>
  .pagewrap {
    flex: 1;
    overflow: auto;
    padding: var(--h-titlebar) var(--sp-6) var(--sp-10);
  }
  :global(.page .pagebar) + .pagewrap {
    padding-top: 0;
  }
  .pagewrap > * {
    max-width: 640px;
    margin-left: auto;
    margin-right: auto;
  }
  header {
    margin-bottom: var(--sp-5);
  }
  header p {
    margin-top: 2px;
  }
  h1 {
    font-size: var(--text-2xl);
    font-weight: var(--w-semibold);
    letter-spacing: var(--tracking-tight);
  }
  .summary {
    display: flex;
    margin-bottom: var(--sp-3);
    overflow: hidden;
  }
  .big {
    flex: none;
    width: 168px;
    display: flex;
    flex-direction: column;
    justify-content: center;
    gap: 2px;
    padding: var(--sp-4);
  }
  .big .num {
    color: var(--danger);
  }
  .big.clear .num {
    color: var(--accent-text);
  }
  .cats {
    flex: 1;
    min-width: 0;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(190px, 1fr));
    align-content: center;
    padding: var(--sp-2);
    border-left: 1px solid var(--border);
  }
  .cat {
    display: flex;
    align-items: center;
    gap: var(--sp-2);
    height: 30px;
    padding: 0 var(--sp-2);
    border-radius: var(--r-md);
    color: var(--fg);
    text-decoration: none;
  }
  .cat:hover {
    background: var(--bg-hover);
  }
  .cat .lbl {
    flex: 1;
    min-width: 0;
    color: var(--fg);
    font-size: var(--text-md);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .count {
    color: var(--fg-2);
    font-variant-numeric: tabular-nums;
  }
  .num {
    font-size: var(--text-3xl);
    font-weight: var(--w-semibold);
    line-height: 1.1;
    font-variant-numeric: tabular-nums;
  }
  .lbl {
    font-size: var(--text-sm);
    color: var(--fg-2);
  }
  .small {
    font-size: var(--text-xs);
  }
  .cat .dot {
    width: 6px;
    height: 6px;
  }
  .dot.danger {
    color: var(--danger);
  }
  .dot.warn {
    color: var(--warn);
  }
  .dot.muted {
    color: var(--fg-3);
  }
  .leak {
    display: flex;
    gap: var(--sp-3);
    align-items: center;
    padding: var(--sp-3) var(--sp-4);
    margin-bottom: var(--sp-6);
  }
  @media (max-width: 560px) {
    .summary {
      flex-direction: column;
    }
    .cats {
      border-left: 0;
      border-top: 1px solid var(--border);
    }
  }
  .badge {
    flex: none;
    display: flex;
    color: var(--fg-2);
  }
  .leaktext {
    flex: 1;
    min-width: 0;
  }
  .leaktext b {
    font-weight: var(--w-semibold);
    color: var(--fg);
  }
  .leaktext p {
    margin-top: 1px;
    font-size: var(--text-sm);
    color: var(--fg-2);
  }
  .okline {
    display: flex;
    align-items: center;
    gap: var(--sp-1);
    color: var(--accent-text) !important;
    font-weight: var(--w-medium);
  }
  .spinner {
    width: 12px;
    height: 12px;
    border: 2px solid var(--border-strong);
    border-top-color: var(--fg-2);
    border-radius: 50%;
    animation: spin 0.8s linear infinite;
  }
  section {
    margin-bottom: var(--sp-6);
  }
  .ghead {
    display: flex;
    gap: var(--sp-2);
    align-items: flex-start;
    margin-bottom: var(--sp-2);
    padding: 0 var(--sp-1);
  }
  .gicon {
    flex: none;
    display: flex;
    padding-top: 1px;
  }
  .gicon.danger {
    color: var(--danger);
  }
  .gicon.warn {
    color: var(--warn);
  }
  .gicon.muted {
    color: var(--fg-3);
  }
  h2 {
    font-size: var(--text-md);
    font-weight: var(--w-semibold);
  }
  h2 em {
    font-style: normal;
    font-weight: var(--w-regular);
    color: var(--fg-3);
  }
  .ghead p {
    font-size: var(--text-xs);
  }
  .rows {
    overflow: hidden;
  }
  .cluster + .cluster,
  .rows > .row + .row,
  .rows > .row + .cluster,
  .rows > .cluster + .row,
  .cluster > .row + .row {
    border-top: 1px solid var(--border);
  }
  .cluster + .cluster,
  .rows > .row + .cluster,
  .rows > .cluster + .row {
    border-top-color: var(--border-strong);
  }
  .row {
    width: 100%;
    min-height: 44px;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 6px var(--sp-3);
    border: 0;
    background: transparent;
    color: var(--fg-3);
    text-align: left;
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
    font-size: var(--text-xs);
    color: var(--fg-2);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
