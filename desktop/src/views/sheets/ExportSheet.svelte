<script lang="ts">
  import Modal from '../../components/Modal.svelte';
  import Switch from '../../components/Switch.svelte';
  import PasswordInput from '../../components/PasswordInput.svelte';
  import { api, failOf, pickSave } from '../../lib/api';
  import { errorText, t } from '../../lib/i18n';
  import { toast } from '../../lib/state.svelte';

  let { onclose }: { onclose: () => void } = $props();
  let format = $state<'csv' | 'json'>('csv');
  let passwords = $state(true);
  let notes = $state(true);
  let totp = $state(true);
  let pw = $state('');
  let error = $state('');
  let busy = $state(false);

  async function run() {
    error = '';
    const stamp = new Date().toISOString().slice(0, 10);
    const path = await pickSave(`presto-export-${stamp}.${format}`, [{ name: format.toUpperCase(), extensions: [format] }]);
    if (!path) return;
    busy = true;
    try {
      const r = await api.export(path, format, passwords, notes, totp, pw);
      pw = '';
      toast(t('exp.done', { n: r.exported }));
      onclose();
    } catch (e) {
      error = errorText(failOf(e));
    }
    busy = false;
  }
</script>

<Modal title={t('exp.title')} icon="upload" {onclose} width={460}>
  <p>{t('exp.body')}</p>
  <div class="formats" role="radiogroup" aria-label={t('exp.format')}>
    {#each [['csv', t('exp.csv'), t('exp.csvHint')], ['json', t('exp.json'), t('exp.jsonHint')]] as [v, name, hint]}
      <button role="radio" aria-checked={format === v} class:on={format === v} onclick={() => (format = v as 'csv' | 'json')}>
        <span class="radio"></span>
        <span><b>{name}</b><span class="faint">{hint}</span></span>
      </button>
    {/each}
  </div>
  <div class="switches">
    <label><span>{t('exp.passwords')}</span><Switch bind:checked={passwords} label={t('exp.passwords')} /></label>
    <label><span>{t('exp.notes')}</span><Switch bind:checked={notes} label={t('exp.notes')} /></label>
    <label><span>{t('exp.totp')}</span><Switch bind:checked={totp} label={t('exp.totp')} /></label>
  </div>
  <div>
    <label class="label" for="exp-pw">{t('common.enterPassword')}</label>
    <PasswordInput id="exp-pw" bind:value={pw} invalid={!!error} onenter={run} />
    {#if error}<p class="error-text">{error}</p>{/if}
  </div>
  {#snippet footer()}
    <button class="btn" onclick={onclose}>{t('common.cancel')}</button>
    <button class="btn primary" disabled={!pw || busy} onclick={run}>{t('exp.button')}</button>
  {/snippet}
</Modal>

<style>
  .formats {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--sp-2);
  }
  .formats button {
    display: flex;
    gap: var(--sp-2);
    align-items: flex-start;
    padding: var(--sp-3);
    border: 1px solid var(--border);
    border-radius: var(--r-lg);
    background: transparent;
    text-align: left;
    color: var(--fg);
    transition:
      border-color var(--dur-fast) var(--ease),
      background var(--dur-fast) var(--ease);
  }
  .formats button > span:last-child {
    display: flex;
    flex-direction: column;
    font-size: var(--text-sm);
  }
  .formats b {
    font-size: var(--text-md);
    font-weight: var(--w-semibold);
  }
  .formats .on {
    border-color: var(--accent-press);
    background: var(--accent-soft);
  }
  .radio {
    width: 14px;
    height: 14px;
    margin-top: 2px;
    flex: none;
    border-radius: var(--r-full);
    border: 1.5px solid var(--border-strong);
  }
  .on .radio {
    border: 4px solid var(--accent-press);
  }
  .switches {
    display: flex;
    flex-direction: column;
    border-radius: var(--r-lg);
    background: var(--bg-group);
  }
  .switches label {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: var(--sp-2) var(--sp-3);
    color: var(--fg);
  }
  .switches label + label {
    border-top: 1px solid var(--border);
  }
</style>
