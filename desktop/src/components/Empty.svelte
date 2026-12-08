<script lang="ts">
  import type { Snippet } from 'svelte';
  let { title, body = '', children }: { icon?: string; title: string; body?: string; tone?: 'accent' | 'ok' | 'muted'; children?: Snippet } = $props();
</script>

<div class="empty">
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
    padding: var(--sp-10) var(--sp-5);
    text-align: center;
  }
  h3 {
    font-size: var(--text-lg);
    font-weight: var(--w-medium);
    color: var(--fg-2);
  }
  p {
    max-width: 260px;
    font-size: var(--text-md);
    color: var(--fg-2);
    text-wrap: pretty;
    word-break: keep-all;
  }
  .actions {
    display: flex;
    gap: var(--sp-2);
    margin-top: var(--sp-4);
    flex-wrap: wrap;
    justify-content: center;
  }
</style>
