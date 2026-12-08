<script lang="ts">
  import Modal from '../../components/Modal.svelte';
  import { api, failOf } from '../../lib/api';
  import { errorText, t } from '../../lib/i18n';
  import { app } from '../../lib/state.svelte';

  let { onclose }: { onclose: () => void } = $props();
  let busy = $state(false);
  let error = $state('');

  async function enable() {
    busy = true;
    try {
      app.status = await api.enableBiometric(t('bio.enableReason'));
      onclose();
    } catch (e) {
      error = errorText(failOf(e));
    }
    busy = false;
  }

  async function later() {
    try {
      app.status = await api.declineBiometric();
    } catch {}
    onclose();
  }
</script>

<Modal title={t('bio.offerTitle')} icon="fingerprint" onclose={later} width={380}>
  <p>{t('bio.offerBody')}</p>
  {#if error}<p class="error-text">{error}</p>{/if}
  {#snippet footer()}
    <button class="btn" onclick={later}>{t('common.notNow')}</button>
    <button class="btn primary" disabled={busy} onclick={enable}>{t('bio.enable')}</button>
  {/snippet}
</Modal>
