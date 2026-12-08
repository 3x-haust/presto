<script lang="ts">
  import Modal from '../../components/Modal.svelte';
  import PasswordInput from '../../components/PasswordInput.svelte';
  import { api, failOf } from '../../lib/api';
  import { errorText, t } from '../../lib/i18n';
  import { toast } from '../../lib/state.svelte';

  let { onclose }: { onclose: () => void } = $props();
  let cur = $state('');
  let a = $state('');
  let b = $state('');
  let error = $state('');
  let busy = $state(false);

  async function run() {
    error = '';
    if (a.length < 8) return (error = t('err.short'));
    if (a !== b) return (error = t('err.mismatch'));
    busy = true;
    try {
      await api.changePassword(cur, a, b);
      toast(t('chg.done'));
      onclose();
    } catch (e) {
      error = errorText(failOf(e));
    }
    busy = false;
  }
</script>

<Modal title={t('chg.title')} icon="key" {onclose} width={400}>
  <p>{t('set.changePasswordHint')}</p>
  <div>
    <label class="label" for="cp0">{t('chg.current')}</label>
    <PasswordInput id="cp0" bind:value={cur} autofocus />
  </div>
  <div>
    <label class="label" for="cp1">{t('common.newPassword')}</label>
    <PasswordInput id="cp1" bind:value={a} />
    <p class="hint">{t('common.rule8')}</p>
  </div>
  <div>
    <label class="label" for="cp2">{t('common.confirmPassword')}</label>
    <PasswordInput id="cp2" bind:value={b} onenter={run} />
  </div>
  {#if error}<p class="error-text">{error}</p>{/if}
  {#snippet footer()}
    <button class="btn" onclick={onclose}>{t('common.cancel')}</button>
    <button class="btn primary" disabled={busy || !cur || !a || !b} onclick={run}>{t('chg.button')}</button>
  {/snippet}
</Modal>
