<script lang="ts">
  import Modal from '../../components/Modal.svelte';
  import PasswordInput from '../../components/PasswordInput.svelte';
  import { api, failOf, pickSave } from '../../lib/api';
  import { errorText, t } from '../../lib/i18n';
  import { toast } from '../../lib/state.svelte';

  let { onclose, id, title }: { onclose: () => void; id: string; title: string } = $props();
  let key = $state('');
  let check = $state('');
  let keyError = $state('');
  let from = $state(localStorage.getItem('presto.shareName') ?? '');
  let pw = $state('');
  let error = $state('');
  let busy = $state(false);

  $effect(() => {
    const k = key.trim();
    check = '';
    keyError = '';
    if (!k) return;
    const timer = setTimeout(() => {
      api
        .shareInspect(k)
        .then((r) => (check = r.check))
        .catch((e) => (keyError = errorText(failOf(e))));
    }, 200);
    return () => clearTimeout(timer);
  });

  async function run() {
    const safe = title.replace(/[^\p{L}\p{N} _-]/gu, '').trim() || 'item';
    const path = await pickSave(`${safe}.prestoshare`, [{ name: 'Presto share', extensions: ['prestoshare'] }]);
    if (!path) return;
    busy = true;
    error = '';
    try {
      await api.shareItem(id, key.trim(), from, pw, path);
      localStorage.setItem('presto.shareName', from);
      pw = '';
      toast(t('share.done'));
      onclose();
    } catch (e) {
      error = errorText(failOf(e));
    }
    busy = false;
  }
</script>

<Modal title={t('share.title', { title })} icon="share" {onclose} width={480}>
  <p>{t('share.body')}</p>
  <div>
    <label class="label" for="sh-key">{t('share.key')}</label>
    <textarea id="sh-key" class="input mono" rows="3" bind:value={key} placeholder={t('share.keyPlaceholder')} spellcheck="false" class:invalid={!!keyError}></textarea>
    {#if keyError}<p class="error-text">{keyError}</p>{/if}
  </div>
  {#if check}
    <div class="check">
      <span class="label">{t('share.check')}</span>
      <span class="digits mono">{check}</span>
      <span class="hint">{t('share.checkHint')}</span>
    </div>
  {/if}
  <div>
    <label class="label" for="sh-from">{t('share.from')}</label>
    <input id="sh-from" class="input" bind:value={from} placeholder={t('share.fromPlaceholder')} />
  </div>
  <div>
    <label class="label" for="sh-pw">{t('common.enterPassword')}</label>
    <PasswordInput id="sh-pw" bind:value={pw} invalid={!!error} />
    {#if error}<p class="error-text">{error}</p>{/if}
  </div>
  {#snippet footer()}
    <button class="btn" onclick={onclose}>{t('common.cancel')}</button>
    <button class="btn primary" disabled={busy || !check || !pw} onclick={run}>{t('share.button')}</button>
  {/snippet}
</Modal>

<style>
  .check {
    display: flex;
    flex-direction: column;
    padding: var(--sp-3) var(--sp-4);
    border-radius: var(--r-lg);
    background: var(--bg-group);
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
