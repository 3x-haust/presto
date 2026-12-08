<script lang="ts">
  import type { Snippet } from 'svelte';
  import Icon from './Icon.svelte';
  let { icon = 'sparkle', title, body = '', tone = 'accent', children }: { icon?: string; title: string; body?: string; tone?: 'accent' | 'ok' | 'muted'; children?: Snippet } = $props();
</script>

<div class="empty">
  <span class="art {tone}">
    <Icon name={icon} size={26} stroke={1.6} />
    <i class="spark s1"></i><i class="spark s2"></i>
  </span>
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
    gap: var(--sp-2);
    padding: var(--sp-8) var(--sp-6);
    text-align: center;
    animation: rise var(--dur-slow) var(--ease-out);
  }
  .art {
    position: relative;
    width: 64px;
    height: 64px;
    display: grid;
    place-items: center;
    margin-bottom: var(--sp-2);
    border-radius: var(--r-2xl);
  }
  .accent {
    background: var(--accent-soft);
    color: var(--accent-text);
  }
  .ok {
    background: var(--ok-soft);
    color: var(--ok);
  }
  .muted {
    background: var(--bg-sunken);
    color: var(--fg-3);
  }
  .spark {
    position: absolute;
    width: 8px;
    height: 8px;
    border-radius: 2px;
    background: var(--spark);
    transform: rotate(45deg);
    animation: twinkle 2.6s var(--ease) infinite;
  }
  .s1 {
    top: -3px;
    right: -2px;
  }
  .s2 {
    bottom: 4px;
    left: -6px;
    width: 5px;
    height: 5px;
    animation-delay: 0.8s;
  }
  h3 {
    font-size: var(--text-lg);
    font-weight: var(--w-semibold);
    color: var(--fg);
  }
  p {
    max-width: 300px;
    font-size: var(--text-md);
    color: var(--fg-2);
  }
  .actions {
    display: flex;
    gap: var(--sp-2);
    margin-top: var(--sp-3);
    flex-wrap: wrap;
    justify-content: center;
  }
</style>
