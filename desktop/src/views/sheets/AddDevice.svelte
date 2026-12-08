<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import Modal from '../../components/Modal.svelte';
  import { api, failOf, on } from '../../lib/api';
  import { errorText, t } from '../../lib/i18n';
  import { app, copyValue, refreshStatus } from '../../lib/state.svelte';
  import type { PairOffer } from '../../lib/types';

  let { onclose }: { onclose: () => void } = $props();
  let offer = $state<PairOffer | null>(null);
  let error = $state('');
  let now = $state(Date.now());
  let joined = $state('');
  let off: (() => void) | null = null;
  const timer = setInterval(() => (now = Date.now()), 5000);

  const left = $derived(offer ? Math.max(0, offer.expires - now) : 0);
  const expired = $derived(!!offer && left === 0);

  async function make() {
    error = '';
    try {
      offer = await api.pairOffer();
      now = Date.now();
    } catch (e) {
      error = errorText(failOf(e));
    }
  }

  async function close() {
    if (!joined) await api.pairCancel().catch(() => {});
    onclose();
  }

  onMount(() => {
    make();
    on('peers', async (p: { name?: string }) => {
      if (p?.name) {
        joined = p.name;
        await refreshStatus();
      }
    }).then((f) => (off = f));
  });

  onDestroy(() => {
    clearInterval(timer);
    off?.();
  });
</script>

<Modal title={t('add.title')} onclose={close} width={420}>
  {#if joined}
    <p class="done">{t('add.done', { name: joined })}</p>
  {:else}
    <p>{t('add.body')}</p>
    {#if offer && !expired}
      <div class="qr" aria-label={t('add.title')}>{@html offer.svg ?? ''}</div>
      <p class="meta">
        <span>{t('add.expires', { min: Math.max(1, Math.ceil(left / 60_000)) })}</span>
        <button class="btn quiet" onclick={() => copyValue(offer!.code, true, 'pair')}>{app.copied === 'pair' ? t('common.copied') : t('add.copy')}</button>
      </p>
      <p class="warn">{t('add.warn')}</p>
    {:else if expired}
      <p class="meta">{t('add.expired')}</p>
    {/if}
    {#if error}<p class="error-text">{error}</p>{/if}
  {/if}
  {#snippet footer()}
    {#if joined}
      <button class="btn primary" onclick={onclose}>{t('common.done')}</button>
    {:else}
      {#if expired || error}<button class="btn" onclick={make}>{t('add.again')}</button>{/if}
      <button class="btn" onclick={close}>{t('common.cancel')}</button>
    {/if}
  {/snippet}
</Modal>

<style>
  .qr {
    display: grid;
    place-items: center;
    margin: var(--sp-4) auto var(--sp-2);
    width: 220px;
    height: 220px;
    border-radius: var(--r-lg);
    overflow: hidden;
    background: #fff;
    box-shadow: inset 0 0 0 1px var(--border);
  }
  .qr :global(svg) {
    width: 100%;
    height: 100%;
  }
  .meta {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: var(--sp-3);
    color: var(--fg-2);
  }
  .warn {
    margin-top: var(--sp-2);
    color: var(--fg-2);
    font-size: var(--text-sm);
    text-align: center;
  }
  .done {
    color: var(--fg);
  }
</style>
