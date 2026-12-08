<script lang="ts" module>
  export type MenuEntry =
    | {
        label: string;
        sub?: string;
        kbd?: string;
        icon?: string;
        checked?: boolean;
        tag?: string;
        danger?: boolean;
        disabled?: boolean;
        onselect: () => void;
      }
    | 'sep';
</script>

<script lang="ts">
  import { onMount, tick } from 'svelte';
  import Icon from './Icon.svelte';

  let {
    anchor,
    items,
    align = 'start',
    width = 0,
    onclose,
  }: { anchor: HTMLElement; items: MenuEntry[]; align?: 'start' | 'end'; width?: number; onclose: () => void } = $props();

  let el = $state<HTMLDivElement>();
  let pos = $state({ top: 0, left: 0, up: false });
  let active = $state(-1);
  const choices = $derived(items.map((x, i) => ({ x, i })).filter((c) => c.x !== 'sep' && !c.x.disabled).map((c) => c.i));

  function place() {
    if (!el) return;
    const a = anchor.getBoundingClientRect();
    const m = el.getBoundingClientRect();
    const vw = window.innerWidth;
    const vh = window.innerHeight;
    let left = align === 'end' ? a.right - m.width : a.left;
    left = Math.max(8, Math.min(left, vw - m.width - 8));
    const up = a.bottom + 4 + m.height > vh - 8 && a.top - 4 - m.height > 8;
    pos = { top: up ? a.top - 4 - m.height : a.bottom + 4, left, up };
  }

  onMount(() => {
    tick().then(() => {
      place();
      el?.focus();
    });
    const down = (e: MouseEvent) => {
      if (el && !el.contains(e.target as Node) && !anchor.contains(e.target as Node)) onclose();
    };
    const resize = () => onclose();
    window.addEventListener('mousedown', down, true);
    window.addEventListener('resize', resize);
    window.addEventListener('blur', resize);
    return () => {
      window.removeEventListener('mousedown', down, true);
      window.removeEventListener('resize', resize);
      window.removeEventListener('blur', resize);
    };
  });

  function choose(i: number) {
    const x = items[i];
    if (!x || x === 'sep' || x.disabled) return;
    onclose();
    x.onselect();
  }

  function keys(e: KeyboardEvent) {
    e.stopPropagation();
    if (e.key === 'Escape') {
      e.preventDefault();
      onclose();
      anchor.focus();
    } else if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
      e.preventDefault();
      const at = choices.indexOf(active);
      const next = e.key === 'ArrowDown' ? (at + 1) % choices.length : (at - 1 + choices.length) % choices.length;
      active = choices[at < 0 && e.key === 'ArrowUp' ? choices.length - 1 : next];
    } else if (e.key === 'Enter' || e.key === ' ') {
      e.preventDefault();
      if (active >= 0) choose(active);
    } else if (e.key === 'Tab') {
      e.preventDefault();
      onclose();
    }
  }
</script>

<div
  class="menu"
  class:up={pos.up}
  bind:this={el}
  role="menu"
  tabindex="-1"
  style="top:{pos.top}px;left:{pos.left}px;{width ? `width:${width}px` : ''}"
  onkeydown={keys}
>
  {#each items as x, i}
    {#if x === 'sep'}
      <div class="sep" role="separator"></div>
    {:else}
      <button
        class="item"
        class:on={active === i}
        class:danger={x.danger}
        class:rich={!!x.sub}
        role="menuitemradio"
        aria-checked={!!x.checked}
        disabled={x.disabled}
        tabindex="-1"
        onmousemove={() => (active = i)}
        onmouseleave={() => (active = -1)}
        onclick={() => choose(i)}
      >
        <span class="mark">
          {#if x.icon}<Icon name={x.icon} size={15} />{:else if x.checked}<Icon name="check" size={13} stroke={2} />{/if}
        </span>
        <span class="text">
          <span class="name">{x.label}{#if x.tag}<em>{x.tag}</em>{/if}</span>
          {#if x.sub}<span class="sub">{x.sub}</span>{/if}
        </span>
        {#if x.kbd}<span class="keys">{x.kbd}</span>{/if}
        {#if x.icon && x.checked !== undefined}<span class="tick">{#if x.checked}<Icon name="check" size={13} stroke={2} />{/if}</span>{/if}
      </button>
    {/if}
  {/each}
</div>

<style>
  .menu {
    position: fixed;
    z-index: 90;
    min-width: 200px;
    max-width: 340px;
    padding: 5px;
    border-radius: var(--r-lg);
    background: var(--bg-elev);
    box-shadow: var(--shadow-md);
    outline: none;
    animation: menu-in var(--dur-fast) var(--ease-out);
    transform-origin: top left;
  }
  .menu.up {
    transform-origin: bottom left;
  }
  @keyframes menu-in {
    from {
      opacity: 0;
      transform: scale(0.98);
    }
  }
  .item {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 6px;
    min-height: 24px;
    padding: 3px 10px 3px 4px;
    border: 0;
    border-radius: var(--r-sm);
    background: transparent;
    color: var(--fg);
    font-size: var(--text-md);
    text-align: left;
  }
  .item.rich {
    align-items: flex-start;
    padding-top: 5px;
    padding-bottom: 6px;
  }
  .item.on {
    background: var(--bg-selected);
  }
  .item:disabled {
    color: var(--fg-3);
  }
  .item.danger {
    color: var(--danger);
  }
  .mark {
    flex: none;
    width: 16px;
    height: 18px;
    display: flex;
    align-items: center;
    justify-content: center;
    color: var(--fg-2);
  }
  .item[aria-checked='true'] .mark:not(:has(+ .text ~ .tick)) {
    color: var(--accent-text);
  }
  .tick {
    flex: none;
    width: 14px;
    margin-left: var(--sp-2);
    display: flex;
    color: var(--accent-text);
  }
  .text {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 1px;
  }
  .name {
    display: flex;
    align-items: baseline;
    gap: 6px;
    line-height: 18px;
    white-space: nowrap;
  }
  .name em {
    font-style: normal;
    font-size: var(--text-xs);
    color: var(--fg-3);
  }
  .sub {
    font-size: var(--text-xs);
    color: var(--fg-2);
    line-height: 1.35;
    white-space: normal;
    word-break: keep-all;
  }
  .keys {
    flex: none;
    margin-left: var(--sp-4);
    font-size: var(--text-sm);
    color: var(--fg-3);
    letter-spacing: 0.04em;
  }
  .sep {
    height: 1px;
    margin: 5px 6px;
    background: var(--border);
  }
</style>
