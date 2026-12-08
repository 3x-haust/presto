<script lang="ts">
  import Icon from '../components/Icon.svelte';
  import Empty from '../components/Empty.svelte';
  import Segmented from '../components/Segmented.svelte';
  import { api } from '../lib/api';
  import { t, type Key } from '../lib/i18n';
  import { app, toastError } from '../lib/state.svelte';
  import { dayLabel, time } from '../lib/util';
  import type { ActivityEntry } from '../lib/types';

  let all = $state<ActivityEntry[]>([]);
  let loaded = $state(false);
  let who = $state<'all' | 'agents' | 'you'>('all');

  $effect(() => {
    void app.revision;
    api
      .activity(null)
      .then((r) => {
        all = r;
        loaded = true;
      })
      .catch(toastError);
  });

  const days = $derived.by(() => {
    const list = all.filter((a) => who === 'all' || (who === 'agents' ? a.by !== 'you' : a.by === 'you'));
    const out: { day: string; list: ActivityEntry[] }[] = [];
    for (const a of list) {
      const d = dayLabel(a.at);
      if (out.at(-1)?.day !== d) out.push({ day: d, list: [] });
      out.at(-1)!.list.push(a);
    }
    return out;
  });

  function action(a: string) {
    const k = `act.${a}`;
    const v = t(k as Key);
    return v === k ? a : v;
  }

  function open(a: ActivityEntry) {
    if (a.item === '-' || !app.items.some((i) => i.id === a.item)) return;
    app.page = { kind: 'items' };
    app.filter = { kind: 'all' };
    app.selected = a.item;
    app.compactPane = 'detail';
  }
</script>

<div class="pagewrap">
  <header>
    <div>
      <h1>{t('act.title')}</h1>
      <p class="muted">{t('act.body')}</p>
    </div>
    <Segmented
      size="sm"
      bind:value={who}
      options={[
        { value: 'all', label: t('act.filterAll') },
        { value: 'agents', label: t('act.filterAgents') },
        { value: 'you', label: t('act.filterYou') },
      ]}
    />
  </header>

  {#if loaded && days.length === 0}
    <Empty icon="clock" tone="muted" title={t('act.empty')} body={t('act.emptyBody')} />
  {/if}

  {#each days as d (d.day)}
    <section>
      <p class="section-title">{d.day}</p>
      <div class="card">
        {#each d.list as a}
          <button class="row" onclick={() => open(a)}>
            <span class="who" class:agent={a.by !== 'you'}><Icon name={a.by === 'you' ? 'user' : 'bot'} size={15} /></span>
            <span class="text">
              <span class="line"><b>{a.by === 'you' ? t('act.you') : a.by}</b> · {action(a.action)} <span class="title">{a.title}</span></span>
              {#if a.why}<span class="why">{t('act.why', { why: a.why })}</span>{/if}
            </span>
            <span class="faint when">{time(a.at)}</span>
          </button>
        {/each}
      </div>
    </section>
  {/each}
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
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: var(--sp-4);
    margin-bottom: var(--sp-5);
    flex-wrap: wrap;
  }
  h1 {
    font-size: var(--text-2xl);
    font-weight: var(--w-bold);
    letter-spacing: var(--tracking-tight);
  }
  section {
    margin-bottom: var(--sp-5);
    animation: rise var(--dur-slow) var(--ease-out) both;
  }
  .section-title {
    margin-bottom: var(--sp-2);
  }
  .card {
    overflow: hidden;
  }
  .row {
    width: 100%;
    display: flex;
    align-items: flex-start;
    gap: var(--sp-3);
    padding: var(--sp-3) var(--sp-4);
    border: 0;
    background: transparent;
    text-align: left;
    color: var(--fg);
  }
  .row + .row {
    border-top: 1px solid var(--border);
  }
  .row:hover {
    background: var(--bg-hover);
  }
  .who {
    width: 28px;
    height: 28px;
    flex: none;
    display: grid;
    place-items: center;
    border-radius: var(--r-full);
    background: var(--bg-sunken);
    color: var(--fg-2);
  }
  .who.agent {
    background: var(--accent-soft);
    color: var(--accent-text);
  }
  .text {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .line {
    color: var(--fg-2);
  }
  .line b {
    color: var(--fg);
    font-weight: var(--w-semibold);
  }
  .title {
    color: var(--fg);
    font-weight: var(--w-medium);
  }
  .why {
    font-size: var(--text-sm);
    color: var(--fg-3);
  }
  .when {
    font-size: var(--text-sm);
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }
</style>
