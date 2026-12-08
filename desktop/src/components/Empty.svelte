<script lang="ts">
  import type { Snippet } from 'svelte';
  import Icon from './Icon.svelte';
  let { icon = 'key', title, body = '', tone = 'muted', children }: { icon?: string; title: string; body?: string; tone?: 'accent' | 'ok' | 'muted'; children?: Snippet } = $props();
</script>

<div class="empty {tone}">
  <span class="art"><Icon name={icon} size={36} stroke={1.25} /></span>
  <h3>{title}</h3>
  {#if body}<p>{body}</p>{/if}
  {#if children}<div class="actions">{@render children()}</div>{/if}
</div>

<style>
  .empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--sp-1);
    padding: var(--sp-8) var(--sp-5);
    text-align: center;
    animation: fade-in var(--dur-slow) var(--ease-out);
  }
  .art {
    display: flex;
    margin-bottom: var(--sp-2);
    color: var(--fg-3);
  }
  .ok .art {
    color: var(--accent-text);
  }
  h3 {
    font-size: var(--text-md);
    font-weight: var(--w-semibold);
    color: var(--fg);
  }
  p {
    max-width: 260px;
    font-size: var(--text-sm);
    color: var(--fg-2);
    text-wrap: pretty;
    word-break: keep-all;
  }
  .actions {
    display: flex;
    gap: var(--sp-2);
    margin-top: var(--sp-3);
    flex-wrap: wrap;
    justify-content: center;
  }
</style>
