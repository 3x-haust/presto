<script lang="ts">
  import Modal from '../../components/Modal.svelte';
  import Icon from '../../components/Icon.svelte';
  import { api, failOf } from '../../lib/api';
  import { errorText, t } from '../../lib/i18n';
  import { app, lockedUI } from '../../lib/state.svelte';

  let { onclose }: { onclose: () => void } = $props();
  let typed = $state('');
  let error = $state('');
  let busy = $state(false);
  const word = t('reset.word');

  async function reset() {
    busy = true;
    error = '';
    try {
      app.status = await api.reset(typed);
      lockedUI();
      app.items = [];
      onclose();
    } catch (e) {
      error = errorText(failOf(e));
    }
    busy = false;
  }
</script>

<Modal title={t('reset.title')} icon="alert" tone="danger" {onclose} width={460}>
  <p>{t('reset.body')}</p>
  <p class="note"><Icon name="info" size={15} />{t('reset.checkOthers')}</p>
  <div>
    <p class="strong">{t('reset.will')}</p>
    <ul>
      <li>{t('reset.will1')}</li>
      <li>{t('reset.will2')}</li>
    </ul>
  </div>
  <div>
    <label class="label" for="reset-confirm">{t('reset.typeHint', { word })}</label>
    <input id="reset-confirm" class="input" bind:value={typed} placeholder={word} autocomplete="off" autocapitalize="off" spellcheck="false" />
    {#if error}<p class="error-text">{error}</p>{/if}
  </div>
  {#snippet footer()}
    <button class="btn" onclick={onclose}>{t('common.cancel')}</button>
    <button class="btn danger" disabled={busy || typed.trim().toLowerCase() !== word.toLowerCase()} onclick={reset}>{t('reset.button')}</button>
  {/snippet}
</Modal>

<style>
  .note {
    display: flex;
    gap: var(--sp-2);
    padding: var(--sp-3);
    border-radius: var(--r-md);
    background: var(--bg-sunken);
    color: var(--fg-2);
  }
  .note :global(svg) {
    margin-top: 2px;
  }
  .strong {
    color: var(--fg);
    font-weight: var(--w-medium);
  }
  ul {
    margin: var(--sp-1) 0 0;
    padding-left: var(--sp-5);
  }
</style>
