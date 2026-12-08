<script lang="ts">
  import Modal from '../../components/Modal.svelte';
  import Icon from '../../components/Icon.svelte';
  import PasswordInput from '../../components/PasswordInput.svelte';
  import { api, failOf } from '../../lib/api';
  import { errorText, t } from '../../lib/i18n';
  import { app, copyValue } from '../../lib/state.svelte';

  let { onclose }: { onclose: () => void } = $props();
  let pw = $state('');
  let key = $state('');
  let error = $state('');

  async function run() {
    try {
      key = (await api.secretKeyShow(pw)).secretKey;
      pw = '';
    } catch (e) {
      error = errorText(failOf(e));
    }
  }
</script>

<Modal title={t('sk.title')} {onclose} width={420}>
  {#if key}
    <div class="key">
      <span class="mono selectable">{key}</span>
      <button class="btn quiet icon" onclick={() => copyValue(key, true, 'secret')} aria-label={t('common.copy')}><Icon name={app.copied === 'secret' ? 'check' : 'copy'} /></button>
    </div>
    <p>{t('set.secretKeyHint')}</p>
  {:else}
    <p>{t('common.enterPassword')}</p>
    <PasswordInput bind:value={pw} autofocus onenter={run} invalid={!!error} />
    {#if error}<p class="error-text">{error}</p>{/if}
  {/if}
  {#snippet footer()}
    {#if key}
      <button class="btn primary" onclick={onclose}>{t('common.done')}</button>
    {:else}
      <button class="btn" onclick={onclose}>{t('common.cancel')}</button>
      <button class="btn primary" disabled={!pw} onclick={run}>{t('common.show')}</button>
    {/if}
  {/snippet}
</Modal>

<style>
  .key {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--sp-2);
    padding: var(--sp-3) var(--sp-4);
    border-radius: var(--r-lg);
    background: var(--bg-group);
    color: var(--fg);
    font-size: var(--text-lg);
    word-break: break-all;
  }
</style>
