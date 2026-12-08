<script lang="ts">
  import Modal from '../../components/Modal.svelte';
  import Icon from '../../components/Icon.svelte';
  import PasswordInput from '../../components/PasswordInput.svelte';
  import WordGrid from '../../components/WordGrid.svelte';
  import { api, failOf, pickSave } from '../../lib/api';
  import { errorText, t } from '../../lib/i18n';
  import { toast, toastError } from '../../lib/state.svelte';

  let { onclose }: { onclose: () => void } = $props();
  let step = $state<'password' | 'keep' | 'check'>('password');
  let pw = $state('');
  let data = $state<{ words: string[]; picks: number[]; kitPath: string } | null>(null);
  let answers = $state(['', '', '']);
  let saved = $state(false);
  let error = $state('');
  let busy = $state(false);

  async function start() {
    busy = true;
    error = '';
    try {
      data = await api.recoveryNewStart(pw);
      pw = '';
      step = 'keep';
    } catch (e) {
      error = errorText(failOf(e));
    }
    busy = false;
  }

  async function save() {
    if (!data) return;
    const path = await pickSave(data.kitPath, [{ name: 'Text', extensions: ['txt'] }]);
    if (!path) return;
    try {
      await api.recoveryNewSaveKit(path);
      saved = true;
    } catch (e) {
      toastError(e);
    }
  }

  async function confirm() {
    busy = true;
    error = '';
    try {
      await api.recoveryNewConfirm(answers.map((a) => a.trim().toLowerCase()));
      toast(t('nrk.done'));
      onclose();
    } catch (e) {
      error = errorText(failOf(e));
    }
    busy = false;
  }

  function cancel() {
    api.recoveryNewCancel().catch(() => {});
    onclose();
  }
</script>

<Modal
  title={step === 'password' ? t('nrk.title') : step === 'keep' ? t('nrk.keepTitle') : t('nrk.checkTitle')}
  icon={step === 'password' ? 'shield' : undefined}
  onclose={cancel}
  width={step === 'keep' ? 520 : 420}
>
  {#if step === 'password'}
    <p>{t('common.enterPassword')}</p>
    <PasswordInput bind:value={pw} autofocus onenter={start} invalid={!!error} />
  {:else if step === 'keep' && data}
    <p>{t('nrk.keepBody')}</p>
    <WordGrid words={data.words} />
    <div><button class="btn" onclick={save}><Icon name={saved ? 'check' : 'download'} />{saved ? t('setup.kitSaved') : t('setup.saveKit')}</button></div>
  {:else if data}
    <p>{t('nrk.checkBody')}</p>
    {#each data.picks as p, i}
      <div>
        <label class="label" for="w{i}">{t('nrk.word', { n: p + 1 })}</label>
        <input id="w{i}" class="input mono" bind:value={answers[i]} autocomplete="off" autocapitalize="off" spellcheck="false" />
      </div>
    {/each}
  {/if}
  {#if error}<p class="error-text">{error}</p>{/if}
  {#snippet footer()}
    <button class="btn" onclick={cancel}>{t('common.cancel')}</button>
    {#if step === 'password'}
      <button class="btn primary" disabled={!pw || busy} onclick={start}>{t('common.next')}</button>
    {:else if step === 'keep'}
      <button class="btn primary" onclick={() => (step = 'check')}>{t('common.next')}</button>
    {:else}
      <button class="btn primary" disabled={busy || answers.some((a) => !a.trim())} onclick={confirm}>{t('common.done')}</button>
    {/if}
  {/snippet}
</Modal>
