<script lang="ts">
  import Icon from './Icon.svelte';
  import { t } from '../lib/i18n';

  let {
    value = $bindable(''),
    placeholder = '',
    autofocus = false,
    invalid = false,
    id,
    clearOnBlur = false,
    onenter,
    mono = false,
    el = $bindable(),
  }: {
    value?: string;
    placeholder?: string;
    autofocus?: boolean;
    invalid?: boolean;
    id?: string;
    clearOnBlur?: boolean;
    onenter?: () => void;
    mono?: boolean;
    el?: HTMLInputElement;
  } = $props();
  let shown = $state(false);

  $effect(() => {
    if (autofocus) el?.focus();
  });

  $effect(() => {
    if (!clearOnBlur) return;
    const clear = () => {
      value = '';
      shown = false;
    };
    window.addEventListener('blur', clear);
    window.addEventListener('pagehide', clear);
    return () => {
      window.removeEventListener('blur', clear);
      window.removeEventListener('pagehide', clear);
    };
  });
</script>

<div class="pw">
  <input
    bind:this={el}
    {id}
    class="input"
    class:invalid
    class:mono
    type={shown ? 'text' : 'password'}
    bind:value
    {placeholder}
    autocomplete="off"
    autocapitalize="off"
    spellcheck="false"
    onkeydown={(e) => e.key === 'Enter' && onenter?.()}
  />
  <button type="button" class="btn quiet icon eye" tabindex="-1" onclick={() => (shown = !shown)} aria-label={shown ? t('common.hide') : t('common.show')}>
    <Icon name={shown ? 'eyeOff' : 'eye'} />
  </button>
</div>

<style>
  .pw {
    position: relative;
  }
  .pw .input {
    padding-right: 32px;
  }
  .eye {
    position: absolute;
    top: 2px;
    right: 2px;
    color: var(--fg-3);
  }
</style>
