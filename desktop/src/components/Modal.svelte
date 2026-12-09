<script lang="ts">
  import type { Snippet } from 'svelte';
  import Icon from './Icon.svelte';
  import { t } from '../lib/i18n';

  let {
    title = '',
    width = 440,
    onclose,
    children,
    footer,
    dismissable = true,
  }: {
    title?: string;
    width?: number;
    onclose?: () => void;
    children: Snippet;
    footer?: Snippet;
    icon?: string;
    tone?: 'accent' | 'danger' | 'ok' | 'warn';
    dismissable?: boolean;
  } = $props();

  function key(e: KeyboardEvent) {
    if (e.key === 'Escape' && dismissable && onclose) {
      e.stopPropagation();
      onclose();
    }
  }
</script>

<svelte:window onkeydown={key} />

<div class="backdrop" role="presentation" onmousedown={(e) => e.target === e.currentTarget && dismissable && onclose?.()}>
  <div class="panel" role="dialog" aria-modal="true" aria-label={title} style="--w:{width}px">
    {#if dismissable && onclose}
      <button class="btn quiet icon close" onclick={onclose} aria-label={t('common.close')}><Icon name="x" /></button>
    {/if}
    {#if title}
      <header><h2>{title}</h2></header>
    {/if}
    <div class="body">{@render children()}</div>
    {#if footer}<footer>{@render footer()}</footer>{/if}
  </div>
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    z-index: 50;
    display: grid;
    place-items: center;
    padding: var(--sp-4);
    background: var(--bg-backdrop);
    animation: fade-in var(--dur) var(--ease);
  }
  .panel {
    position: relative;
    width: min(var(--w), 100%);
    max-height: calc(100vh - 2 * var(--sp-6));
    overflow: auto;
    padding: var(--sp-6);
    border-radius: var(--r-2xl);
    background: var(--bg-elev);
    box-shadow: var(--shadow-lg);
    animation: pop var(--dur-slow) var(--ease-out);
  }
  .close {
    position: absolute;
    top: var(--sp-4);
    right: var(--sp-4);
  }
  header {
    margin-bottom: var(--sp-3);
    padding-right: var(--sp-6);
  }
  h2 {
    font-size: var(--text-xl);
    font-weight: var(--w-bold);
    letter-spacing: var(--tracking-tight);
    line-height: 24px;
  }
  .body {
    display: flex;
    flex-direction: column;
    gap: var(--sp-3);
    color: var(--fg-2);
  }
  footer {
    display: flex;
    justify-content: flex-end;
    gap: var(--sp-2);
    margin-top: var(--sp-6);
    flex-wrap: wrap;
  }
</style>
