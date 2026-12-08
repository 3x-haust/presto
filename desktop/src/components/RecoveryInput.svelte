<script lang="ts">
  import Icon from './Icon.svelte';
  import { api, pickFile } from '../lib/api';
  import { t } from '../lib/i18n';
  import { toastError } from '../lib/state.svelte';

  let {
    value = $bindable(''),
    mode = $bindable('words'),
    allowPieces = false,
    invalid = false,
  }: { value?: string; mode?: 'words' | 'pieces'; allowPieces?: boolean; invalid?: boolean } = $props();

  const pieceCount = $derived((value.match(/PS-[A-Z0-9-]+/gi) ?? []).length);
  const wordCount = $derived(value.trim() ? value.trim().split(/\s+/).length : 0);

  async function openFile() {
    const path = await pickFile([{ name: 'Text', extensions: ['txt'] }]);
    if (!path) return;
    try {
      const r = await api.recoveryFromFile(path);
      if (r.piece) {
        mode = 'pieces';
        value = value.trim() ? `${value.trim()}\n${r.piece}` : r.piece;
      } else if (r.words) {
        mode = 'words';
        value = r.words;
      }
    } catch (e) {
      toastError(e);
    }
  }
</script>

<div class="rec">
  <textarea
    class="input mono"
    class:invalid
    rows={mode === 'pieces' ? 4 : 3}
    bind:value
    placeholder={mode === 'pieces' ? 'PS-XXXXX-XXXXX-…' : 'orbit velvet candle harvest …'}
    autocomplete="off"
    autocapitalize="off"
    spellcheck="false"
  ></textarea>
  <div class="row">
    <button class="btn" type="button" onclick={openFile}>
      <Icon name="file" />{mode === 'pieces' ? t('forgot.openPiece') : t('forgot.openKit')}
    </button>
    <span class="count faint">
      {#if mode === 'pieces'}{t('forgot.piecesCount', { n: pieceCount })}{:else}{wordCount} / 12{/if}
    </span>
  </div>
  {#if allowPieces}
    <button
      class="btn link"
      type="button"
      onclick={() => {
        mode = mode === 'words' ? 'pieces' : 'words';
        value = '';
      }}>{mode === 'words' ? t('forgot.usePieces') : t('forgot.useWords')}</button
    >
  {/if}
</div>

<style>
  .rec {
    display: flex;
    flex-direction: column;
    gap: var(--sp-2);
    align-items: flex-start;
  }
  textarea {
    font-size: var(--text-md);
  }
  .row {
    display: flex;
    width: 100%;
    align-items: center;
    justify-content: space-between;
    gap: var(--sp-2);
  }
  .count {
    font-size: var(--text-sm);
    font-variant-numeric: tabular-nums;
  }
</style>
