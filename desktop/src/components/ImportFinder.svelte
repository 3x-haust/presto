<script lang="ts">
  import { onMount } from 'svelte';
  import AppIcon from './AppIcon.svelte';
  import Icon from './Icon.svelte';
  import { api, inTauri, on, pickFile, type Browser, type Candidate } from '../lib/api';
  import { t } from '../lib/i18n';
  import { refreshAll, toastError } from '../lib/state.svelte';
  import { ago } from '../lib/util';
  import { guideFound, guideStart } from '../lib/buddy';

  let { onimported, onpick, onopen, onfound, cards = false }: { onimported?: (n: number) => void; onpick?: (path: string) => void; onopen?: (b: Browser) => void; cards?: boolean; onfound?: (c: Candidate) => void } = $props();

  let found = $state<Candidate[] | null>(null);
  let sources = $state<Browser[]>([]);
  let done = $state<Record<string, number | 'busy' | 'trashed'>>({});
  let opened = $state(false);
  let guiding = false;
  const seen = new Set<string>();

  async function scan() {
    try {
      const list = await api.importCandidates();
      const fresh = found ? list.filter((c) => !seen.has(c.path)) : [];
      for (const c of list) seen.add(c.path);
      for (const c of fresh) onfound?.(c);
      const keep = (found ?? []).filter((c) => done[c.path] !== undefined && !list.some((x) => x.path === c.path));
      found = [...list, ...keep];
    } catch {
      found ??= [];
    }
  }

  onMount(() => {
    scan();
    api
      .browsersInstalled()
      .then((list) => {
        const passwords = list.some((b) => b.id === 'passwords');
        sources = list.filter((b) => !(passwords && b.kind === 'safari'));
      })
      .catch(() => {});
    const timer = setInterval(scan, 2500);
    let off: (() => void) | undefined;
    if (inTauri) on('export-saved', saved).then((f) => (off = f));
    return () => {
      clearInterval(timer);
      off?.();
    };
  });

  async function saved(p: { path: string; name: string }) {
    if (!guiding) return;
    guiding = false;
    seen.add(p.path);
    const c: Candidate = { path: p.path, name: p.name, source: '', count: 0, modified: Date.now() };
    found = [c, ...(found ?? []).filter((x) => x.path !== p.path)];
    const n = await take(c);
    guideFound('export', n === null ? t('guide.doneFile', { name: p.name }) : n ? t('guide.doneImport', { n }) : t('guide.doneSame'));
  }

  async function take(c: Candidate): Promise<number | null> {
    done[c.path] = 'busy';
    try {
      const r = await api.importCommit(c.path);
      done[c.path] = r.imported;
      await refreshAll();
      onimported?.(r.imported);
      return r.imported;
    } catch (e) {
      delete done[c.path];
      toastError(e);
      return null;
    }
  }

  async function trash(c: Candidate) {
    try {
      await api.trashExport(c.path);
      done[c.path] = 'trashed';
    } catch (e) {
      toastError(e);
    }
  }

  async function open(b: Browser) {
    opened = true;
    try {
      await api.openExportPage(b.id);
      guiding = true;
      guideStart('export', b);
      onopen?.(b);
    } catch (e) {
      toastError(e);
    }
  }

  async function choose() {
    const p = await pickFile([{ name: 'CSV / JSON', extensions: ['csv', 'json', 'txt'] }]);
    if (p) onpick?.(p);
  }
</script>

<div class="finder">
  {#if found?.length}
    <section>
      <p class="glist-cap">{t('find.found')}</p>
      <ul class="glist">
        {#each found as c (c.path)}
          {@const d = done[c.path]}
          <li class="file" class:in={typeof d === 'number' || d === 'trashed'}>
            <span class="doc"><Icon name="file" size={16} stroke={2} /></span>
            <div class="grow">
              <b>{c.name}</b>
              <span>{d === 'trashed' ? t('find.trashed') : typeof d === 'number' ? t('find.trashHint') : t('find.meta', { source: c.source, n: c.count, when: ago(c.modified) })}</span>
            </div>
            {#if typeof d === 'number'}
              <span class="state-ok"><Icon name="check" size={14} stroke={2.2} />{t('find.imported', { n: d })}</span>
              <button class="btn" onclick={() => trash(c)}>{t('find.trash')}</button>
            {:else if d === 'trashed'}
              <span class="state-ok"><Icon name="check" size={14} stroke={2.2} />{t('find.imported', { n: '' }).trim()}</span>
            {:else}
              <button class="btn" disabled={d === 'busy'} onclick={() => take(c)}>{t('find.import')}</button>
            {/if}
          </li>
        {/each}
      </ul>
    </section>
  {:else if found}
    <p class="none">{t('find.none')}</p>
  {/if}

  {#if sources.length}
    <section>
      <p class="glist-cap">{t('find.from')}</p>
      {#if cards}
        <div class="cards small">
          {#each sources as b (b.id)}
            <div class="cardx">
              <AppIcon name={b.name} icon={b.icon} size={36} />
              <b>{b.name}</b>
              <div class="act"><button class="btn" onclick={() => open(b)}>{t('onb.export')}</button></div>
            </div>
          {/each}
        </div>
      {:else}
      <ul class="glist">
        {#each sources as b (b.id)}
          <li>
            <AppIcon name={b.name} icon={b.icon} size={30} />
            <div class="grow"><b>{b.name}</b></div>
            <button class="btn" onclick={() => open(b)}>{t('find.open')}<Icon name="external" size={13} stroke={1.8} /></button>
          </li>
        {/each}
      </ul>
      {/if}
      {#if opened && !cards}<p class="note">{t('find.opened')}</p>{/if}
    </section>
  {/if}

  <p class="foot">
    <button class="btn link" onclick={choose}>{t('find.choose')}</button>
    <span>{t('find.drop')}</span>
  </p>
</div>

<style>
  .finder {
    display: flex;
    flex-direction: column;
    gap: var(--sp-5);
    text-align: left;
  }
  .doc {
    flex: none;
    width: 30px;
    height: 30px;
    display: grid;
    place-items: center;
    border-radius: 8px;
    background: var(--bg-panel);
    color: var(--fg-2);
    box-shadow: inset 0 0 0 1px var(--border-strong);
  }
  .file.in .doc {
    color: var(--ok);
  }
  .none {
    padding: var(--sp-4);
    border-radius: var(--r-xl);
    background: var(--bg-group);
    color: var(--fg-2);
    text-align: center;
  }
  .note {
    margin: var(--sp-2) 0 0 var(--sp-1);
    font-size: var(--text-sm);
    color: var(--fg-2);
  }
  .foot {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--sp-2);
    font-size: var(--text-sm);
    color: var(--fg-3);
  }
  .foot .btn {
    font-size: var(--text-sm);
    color: var(--fg);
  }
</style>
