<script lang="ts">
  import Modal from '../../components/Modal.svelte';
  import ItemIcon from '../../components/ItemIcon.svelte';
  import { api, failOf } from '../../lib/api';
  import { errorText, t, typeName } from '../../lib/i18n';
  import { app, refreshAll, toast } from '../../lib/state.svelte';

  let { onclose, path }: { onclose: () => void; path: string } = $props();
  let info = $state<Awaited<ReturnType<typeof api.receivePreview>> | null>(null);
  let error = $state('');
  let busy = $state(false);

  $effect(() => {
    api
      .receivePreview(path)
      .then((r) => (info = r))
      .catch((e) => (error = errorText(failOf(e))));
  });

  async function add() {
    busy = true;
    try {
      const r = await api.receiveCommit(path);
      await refreshAll();
      app.page = { kind: 'items' };
      app.filter = { kind: 'all' };
      app.selected = r.id;
      toast(t('recv.done', { title: info?.title ?? '' }));
      onclose();
    } catch (e) {
      error = errorText(failOf(e));
    }
    busy = false;
  }
</script>

<Modal title={t('recv.title')} icon="download" {onclose} width={420}>
  {#if info}
    <div class="item card">
      <ItemIcon type={info.type} title={info.title} size={40} />
      <div>
        <b>{info.title}</b>
        <span class="faint">{typeName(info.type)}{info.subtitle ? ` · ${info.subtitle}` : ''}</span>
      </div>
    </div>
    <p class="from">{t('recv.from', { name: info.from })}</p>
    <div class="check">
      <span class="label">{t('recv.check')}</span>
      <span class="digits mono">{info.check}</span>
      <span class="hint">{t('recv.checkHint')}</span>
    </div>
  {/if}
  {#if error}<p class="error-text">{error}</p>{/if}
  {#snippet footer()}
    <button class="btn" onclick={onclose}>{t('common.cancel')}</button>
    <button class="btn primary" disabled={!info || busy} onclick={add}>{t('recv.button')}</button>
  {/snippet}
</Modal>

<style>
  .item {
    display: flex;
    gap: var(--sp-3);
    align-items: center;
    padding: var(--sp-3);
  }
  .item div {
    display: flex;
    flex-direction: column;
  }
  .item b {
    color: var(--fg);
    font-size: var(--text-lg);
  }
  .from {
    color: var(--fg);
    font-weight: var(--w-medium);
  }
  .check {
    display: flex;
    flex-direction: column;
    padding: var(--sp-3) var(--sp-4);
    border-radius: var(--r-lg);
    background: var(--accent-soft);
  }
  .check .label {
    margin: 0;
  }
  .digits {
    font-size: var(--text-xl);
    color: var(--fg);
    letter-spacing: 0.04em;
  }
</style>
