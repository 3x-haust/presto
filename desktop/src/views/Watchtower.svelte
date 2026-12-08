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
    <div class="summary">
      <div class="tile big" class:clear={total === 0}>
        <span class="num">{total}</span>
        <span class="lbl">{t('wt.fix')}</span>
        <span class="faint small">{t('wt.checked', { n: checked })}</span>
      </div>
      {#each groups as g}
        <a class="tile" href={`#wt-${g.problem}`}>
          <span class="dot {TONE[g.problem]}"></span>
          <span class="num sm">{g.list.length}</span>
          <span class="lbl">{t(`wt.${g.problem}` as Key)}</span>
        </a>
      {/each}
    </div>

    <div class="card leak">
      <span class="badge"><Icon name="shieldAlert" size={18} /></span>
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
            <span class="gicon {TONE[g.problem]}"><Icon name={ICON[g.problem]} size={15} /></span>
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
                      <ItemIcon type={it.type} title={it.title} size={28} />
                      <span class="text"><b>{it.title}</b><span class="faint">{it.subtitle ?? ''}</span></span>
                      <Icon name="chevronRight" size={14} />
                    </button>
                  {/each}
                </div>
              {:else}
                {#each f.items as it}
                  <button class="row" onclick={() => open(it.id)}>
                    <ItemIcon type={it.type} title={it.title} size={28} />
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
    max-width: 680px;
    margin-left: auto;
    margin-right: auto;
  }
  header {
    margin-bottom: var(--sp-5);
  }
  h1 {
    font-size: var(--text-2xl);
    font-weight: var(--w-bold);
    letter-spacing: var(--tracking-tight);
  }
  .summary {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(120px, 1fr));
    gap: var(--sp-2);
    margin-bottom: var(--sp-4);
  }
  .tile {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: var(--sp-3);
    border-radius: var(--r-lg);
    background: var(--bg-sunken);
    color: var(--fg);
    text-decoration: none;
    animation: rise var(--dur-slow) var(--ease-out) both;
  }
  a.tile:hover {
    background: var(--bg-hover);
  }
  .tile.big {
    grid-row: span 2;
    justify-content: center;
    background: var(--danger-soft);
  }
  .tile.big.clear {
    background: var(--ok-soft);
  }
  .num {
    font-size: var(--text-3xl);
    font-weight: var(--w-bold);
    line-height: 1;
    font-variant-numeric: tabular-nums;
  }
  .num.sm {
    font-size: var(--text-xl);
  }
  .lbl {
    font-size: var(--text-sm);
    font-weight: var(--w-medium);
    color: var(--fg-2);
  }
  .small {
    font-size: var(--text-xs);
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
    align-items: flex-start;
    padding: var(--sp-4);
    margin-bottom: var(--sp-6);
  }
  .badge {
    width: 34px;
    height: 34px;
    flex: none;
    display: grid;
    place-items: center;
    border-radius: var(--r-md);
    background: var(--accent-soft);
    color: var(--accent-text);
  }
  .leaktext {
    flex: 1;
    min-width: 0;
  }
  .leaktext b {
    color: var(--fg);
  }
  .leaktext p {
    margin-top: 2px;
    font-size: var(--text-sm);
    color: var(--fg-2);
  }
  .okline {
    display: flex;
    align-items: center;
    gap: var(--sp-1);
    color: var(--ok) !important;
    font-weight: var(--w-medium);
  }
  .spinner {
    width: 12px;
    height: 12px;
    border: 2px solid var(--border-strong);
    border-top-color: var(--accent);
    border-radius: 50%;
    animation: spin 0.8s linear infinite;
  }
  section {
    margin-bottom: var(--sp-6);
    animation: rise var(--dur-slow) var(--ease-out) both;
  }
  .ghead {
    display: flex;
    gap: var(--sp-3);
    align-items: flex-start;
    margin-bottom: var(--sp-2);
  }
  .gicon {
    width: 28px;
    height: 28px;
    flex: none;
    display: grid;
    place-items: center;
    border-radius: var(--r-md);
  }
  .gicon.danger {
    background: var(--danger-soft);
    color: var(--danger);
  }
  .gicon.warn {
    background: var(--warn-soft);
    color: var(--warn);
  }
  .gicon.muted {
    background: var(--bg-sunken);
    color: var(--fg-3);
  }
  h2 {
    font-size: var(--text-lg);
    font-weight: var(--w-semibold);
  }
  h2 em {
    font-style: normal;
    font-weight: var(--w-regular);
    color: var(--fg-3);
  }
  .ghead p {
    font-size: var(--text-sm);
  }
  .rows {
    overflow: hidden;
  }
  .cluster {
    background: var(--bg-sunken);
  }
  .cluster + .cluster,
  .rows > .row + .row,
  .rows > .row + .cluster,
  .rows > .cluster + .row {
    border-top: 1px solid var(--border);
  }
  .row {
    width: 100%;
    display: flex;
    align-items: center;
    gap: var(--sp-3);
    padding: var(--sp-2) var(--sp-4);
    border: 0;
    background: transparent;
    color: var(--fg-3);
    text-align: left;
    transition: background var(--dur-fast) var(--ease);
  }
  .row:hover {
    background: var(--bg-hover);
  }
  .text {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }
  .text b {
    font-weight: var(--w-medium);
    color: var(--fg);
  }
  .text span {
    font-size: var(--text-sm);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
