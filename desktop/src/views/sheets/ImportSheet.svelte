<script lang="ts">
  import Modal from '../../components/Modal.svelte';
  import Icon from '../../components/Icon.svelte';
  import ItemIcon from '../../components/ItemIcon.svelte';
  import { api, pickFile } from '../../lib/api';
  import { has, t, type Key } from '../../lib/i18n';
  import { refreshAll, toastError } from '../../lib/state.svelte';
  import { siteHost } from '../../lib/kinds';

  let { onclose, path: initial }: { onclose: () => void; path?: string } = $props();
  let path = $state<string | null>(null);
  let plan = $state<Awaited<ReturnType<typeof api.importPreview>> | null>(null);
  let done = $state<{ imported: number } | null>(null);
  let busy = $state(false);

  function reason(r: string) {
    const k = `imp.reason.${r}`;
    return has(k) ? t(k as Key) : r;
  }

  async function preview(p: string) {
    busy = true;
    try {
      plan = await api.importPreview(p);
      path = p;
    } catch (e) {
      toastError(e);
    }
    busy = false;
  }

  $effect(() => {
    if (initial && !path) preview(initial);
  });

  async function choose() {
    const p = await pickFile([{ name: 'CSV / JSON', extensions: ['csv', 'json', 'txt'] }]);
    if (p) await preview(p);
  }

  async function commit() {
    if (!path) return;
    busy = true;
    try {
      done = await api.importCommit(path);
      await refreshAll();
    } catch (e) {
      toastError(e);
    }
    busy = false;
  }
</script>

<Modal title={done ? t('imp.doneTitle', { n: done.imported }) : t('imp.title')} icon={done ? 'check' : 'download'} tone={done ? 'ok' : 'accent'} {onclose} width={480}>
  {#if done}
    <p>{t('imp.doneBody')}</p>
  {:else if !plan}
    <p>{t('imp.body')}</p>
    <button class="drop" onclick={choose} disabled={busy}>
      <Icon name="file" size={22} />
      <span>{t('common.chooseFile')}</span>
      <span class="faint small">CSV · JSON</span>
    </button>
  {:else}
    <div class="summary">
      <span class="pill ok"><i class="dot"></i>{t('imp.new', { n: plan.items.length })}</span>
      {#if plan.skipped.length}<span class="pill"><i class="dot"></i>{t('imp.skipped', { n: plan.skipped.length })}</span>{/if}
      <span class="faint">{t('imp.from', { source: plan.source })}</span>
    </div>
    {#if plan.items.length === 0}
      <p>{t('imp.nothing')}</p>
    {:else}
      <ul class="rows">
        {#each plan.items.slice(0, 50) as it}
          <li><ItemIcon type={it.type} title={it.title} size={24} /><span class="title">{it.title}</span><span class="faint">{it.site ? siteHost(it.site) : ''}</span></li>
        {/each}
      </ul>
    {/if}
    {#if plan.skipped.length}
      <p class="section-title">{t('imp.skippedTitle')}</p>
      <ul class="rows skipped">
        {#each plan.skipped as s}
          <li><span class="title">{s.title || `#${s.row}`}</span><span class="faint">{reason(s.reason)}</span></li>
        {/each}
      </ul>
    {/if}
  {/if}
  {#snippet footer()}
    {#if done}
      <button class="btn primary" onclick={onclose}>{t('common.done')}</button>
    {:else if plan}
      <button class="btn" onclick={choose}>{t('common.chooseFile')}</button>
      <button class="btn primary" disabled={busy || plan.items.length === 0} onclick={commit}>{t('imp.button', { n: plan.items.length })}</button>
    {:else}
      <button class="btn" onclick={onclose}>{t('common.cancel')}</button>
    {/if}
  {/snippet}
</Modal>

<style>
  .drop {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--sp-1);
    padding: var(--sp-6);
    border: 1.5px dashed var(--border-strong);
    border-radius: var(--r-lg);
    background: var(--bg-group);
    color: var(--fg-2);
    font-weight: var(--w-medium);
    transition: border-color var(--dur-fast) var(--ease);
  }
  .drop:hover {
    border-color: var(--accent-press);
    color: var(--accent-text);
  }
  .small {
    font-size: var(--text-xs);
  }
  .summary {
    display: flex;
    gap: var(--sp-2);
    align-items: center;
    flex-wrap: wrap;
  }
  .pill {
    display: inline-flex;
    align-items: center;
    gap: var(--sp-1);
    padding: 2px var(--sp-2);
    border-radius: var(--r-full);
    background: var(--bg-group);
    color: var(--fg-2);
    font-size: var(--text-sm);
    font-weight: var(--w-medium);
  }
  .pill .dot {
    width: 6px;
    height: 6px;
    color: var(--fg-3);
  }
  .pill.ok {
    background: var(--accent-soft);
    color: var(--accent-text);
  }
  .pill.ok .dot {
    color: var(--accent-press);
  }
  .rows {
    max-height: 220px;
    overflow: auto;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .rows li {
    display: flex;
    align-items: center;
    gap: var(--sp-2);
    padding: var(--sp-1) 0;
  }
  .title {
    flex: 1;
    color: var(--fg);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .skipped li {
    padding: 2px 0;
    font-size: var(--text-sm);
  }
</style>
