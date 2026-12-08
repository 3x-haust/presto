<script lang="ts">
  import Empty from '../components/Empty.svelte';
  import Segmented from '../components/Segmented.svelte';
  import { api } from '../lib/api';
  import { t, type Key } from '../lib/i18n';
  import { app } from '../lib/state.svelte';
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
      .catch(() => (loaded = true));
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
    <h1>{t('act.title')}</h1>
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
    <Empty title={t('act.empty')} />
  {/if}

  {#each days as d (d.day)}
    <section>
      <p class="section-title">{d.day}</p>
      <div class="box">
        {#each d.list as a}
          <button class="row" onclick={() => open(a)}>
            <span class="text">
              <span class="title">{a.title}</span>
              <span class="line">{[a.by === 'you' ? t('act.you') : a.by, action(a.action), a.why].filter(Boolean).join(' · ')}</span>
            </span>
            <span class="when">{time(a.at)}</span>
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
    padding: var(--sp-6) var(--sp-6) var(--sp-10);
  }
  .pagewrap > * {
    max-width: 600px;
    margin-left: auto;
    margin-right: auto;
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--sp-4);
    margin-bottom: var(--sp-6);
    flex-wrap: wrap;
  }
  h1 {
    font-size: var(--text-2xl);
    font-weight: var(--w-semibold);
    line-height: var(--lh-tight);
  }
  section {
    margin-bottom: var(--sp-6);
  }
  .section-title {
    margin: 0 0 var(--sp-2) var(--sp-1);
  }
  .box {
    border-radius: var(--r-xl);
    box-shadow: inset 0 0 0 1px var(--border);
    overflow: hidden;
  }
  .row {
    position: relative;
    width: 100%;
    min-height: 48px;
    display: flex;
    align-items: center;
    gap: var(--sp-3);
    padding: 7px var(--sp-4);
    border: 0;
    background: transparent;
    text-align: left;
    color: var(--fg);
  }
  .row + .row::before {
    content: '';
    position: absolute;
    top: 0;
    left: var(--sp-4);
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
  .title {
    font-weight: var(--w-medium);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .line {
    font-size: var(--text-sm);
    color: var(--fg-2);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .when {
    font-size: var(--text-sm);
    color: var(--fg-2);
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }
</style>
