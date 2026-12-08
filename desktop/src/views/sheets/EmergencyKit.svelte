<script lang="ts">
  import Modal from '../../components/Modal.svelte';
  import Icon from '../../components/Icon.svelte';
  import RecoveryInput from '../../components/RecoveryInput.svelte';
  import { api, failOf, pickFolder } from '../../lib/api';
  import { errorText, t } from '../../lib/i18n';

  let { onclose }: { onclose: () => void } = $props();
  let people = $state(3);
  let need = $state(2);
  let words = $state('');
  let folder = $state('');
  let error = $state('');
  let busy = $state(false);
  let done = $state<{ paths: string[]; folder: string } | null>(null);

  $effect(() => {
    if (!folder) api.defaultFolder().then((r) => (folder = r.folder)).catch(() => {});
  });
  $effect(() => {
    if (need > people) need = people;
    if (need < 2) need = 2;
  });

  async function choose() {
    const f = await pickFolder();
    if (f) folder = f;
  }

  async function make() {
    busy = true;
    error = '';
    try {
      done = await api.emergencyKit(words, people, need, folder);
      words = '';
    } catch (e) {
      error = errorText(failOf(e));
    }
    busy = false;
  }
</script>

<Modal title={done ? t('ek.doneTitle') : t('ek.title')} {onclose} width={480}>
  {#if done}
    <p>{t('ek.doneBody')}</p>
    <ul class="files">
      {#each done.paths as p}<li><span class="mono">{p.split('/').pop()}</span></li>{/each}
    </ul>
  {:else}
    <p>{t('ek.body')}</p>
    <div class="pickers">
      <div class="stepper">
        <span class="label">{t('ek.people')}</span>
        <div class="ctl">
          <button class="btn icon" disabled={people <= 2} onclick={() => people--}>−</button>
          <b>{people}</b>
          <button class="btn icon" disabled={people >= 16} onclick={() => people++}>+</button>
        </div>
      </div>
      <div class="stepper">
        <span class="label">{t('ek.need')}</span>
        <div class="ctl">
          <button class="btn icon" disabled={need <= 2} onclick={() => need--}>−</button>
          <b>{need}</b>
          <button class="btn icon" disabled={need >= people} onclick={() => need++}>+</button>
        </div>
      </div>
    </div>
    <p class="summary">{t('ek.summary', { need, people })}</p>
    <div>
      <span class="label">{t('ek.words')}</span>
      <RecoveryInput bind:value={words} />
    </div>
    <div>
      <span class="label">{t('ek.folder')}</span>
      <button class="btn folder" onclick={choose}><span class="path">{folder || t('common.chooseFolder')}</span></button>
    </div>
    {#if error}<p class="error-text">{error}</p>{/if}
  {/if}
  {#snippet footer()}
    {#if done}
      <button class="btn primary" onclick={onclose}>{t('common.done')}</button>
    {:else}
      <button class="btn" onclick={onclose}>{t('common.cancel')}</button>
      <button class="btn primary" disabled={busy || !words.trim() || !folder} onclick={make}>{t('ek.button', { n: people })}</button>
    {/if}
  {/snippet}
</Modal>

<style>
  .pickers {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--sp-3);
  }
  .ctl {
    display: flex;
    align-items: center;
    gap: var(--sp-3);
  }
  .ctl b {
    min-width: 20px;
    text-align: center;
    font-size: var(--text-lg);
    color: var(--fg);
    font-variant-numeric: tabular-nums;
  }
  .summary {
    color: var(--fg);
    font-weight: var(--w-medium);
  }
  .folder {
    max-width: 100%;
  }
  .path {
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .files {
    margin: 0;
    padding: var(--sp-3);
    list-style: none;
    border-radius: var(--r-lg);
    background: var(--bg-group);
  }
  .files li {
    display: flex;
    align-items: center;
    gap: var(--sp-2);
    padding: 2px 0;
    color: var(--fg);
    font-size: var(--text-sm);
  }
</style>
