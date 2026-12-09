<script lang="ts">
  import { onMount, tick } from 'svelte';
  import Icon from '../../components/Icon.svelte';
  import { KINDS } from '../../lib/kinds';
  import { t, typeName } from '../../lib/i18n';
  import { app } from '../../lib/state.svelte';

  let { anchor, onclose }: { anchor: HTMLElement; onclose: () => void } = $props();

  type Choice = { key: string; label: string; icon: string; run: () => void; extra?: boolean };

  let q = $state('');
  let active = $state(0);
  let el = $state<HTMLDivElement>();
  let input = $state<HTMLInputElement>();
  let pos = $state({ top: 0, left: 0 });

  const choices = $derived.by<Choice[]>(() => {
    const s = q.trim().toLowerCase();
    const kinds: Choice[] = KINDS.map((k) => ({ key: k.type, label: typeName(k.type), icon: k.icon, run: () => pick(k.type) }));
    const extra: Choice[] = [
      { key: 'gen', label: t('gen.title'), icon: 'wand', run: () => go(() => (app.page = { kind: 'generator' })), extra: true },
      { key: 'import', label: t('plus.import'), icon: 'download', run: () => go(() => (app.sheet = { name: 'import' })), extra: true },
    ];
    const all = [...kinds, ...extra];
    return s ? all.filter((c) => c.label.toLowerCase().includes(s) || c.key.includes(s)) : all;
  });

  $effect(() => {
    void q;
    active = 0;
  });

  function pick(type: string) {
    onclose();
    app.page = { kind: 'items' };
    app.editing = { id: null, type };
    app.compactPane = 'detail';
  }

  function go(fn: () => void) {
    onclose();
    fn();
  }

  function place() {
    if (!el) return;
    const a = anchor.getBoundingClientRect();
    const m = el.getBoundingClientRect();
    const left = Math.max(8, Math.min(a.right - m.width, window.innerWidth - m.width - 8));
    pos = { top: a.bottom + 6, left };
  }

  onMount(() => {
    tick().then(() => {
      place();
      input?.focus();
    });
    const down = (e: MouseEvent) => {
      if (el && !el.contains(e.target as Node) && !anchor.contains(e.target as Node)) onclose();
    };
    window.addEventListener('mousedown', down, true);
    window.addEventListener('resize', onclose);
    return () => {
      window.removeEventListener('mousedown', down, true);
      window.removeEventListener('resize', onclose);
    };
  });

  function keys(e: KeyboardEvent) {
    e.stopPropagation();
    if (e.key === 'Escape') {
      e.preventDefault();
      onclose();
      anchor.focus();
    } else if (e.key === 'ArrowDown') {
      e.preventDefault();
      active = Math.min(choices.length - 1, active + 1);
      el?.querySelector(`[data-i="${active}"]`)?.scrollIntoView({ block: 'nearest' });
    } else if (e.key === 'ArrowUp') {
      e.preventDefault();
      active = Math.max(0, active - 1);
      el?.querySelector(`[data-i="${active}"]`)?.scrollIntoView({ block: 'nearest' });
    } else if (e.key === 'Enter') {
      e.preventDefault();
      choices[active]?.run();
    }
  }
</script>

<div class="picker" bind:this={el} role="menu" tabindex="-1" style="top:{pos.top}px;left:{pos.left}px" onkeydown={keys}>
  <label class="find">
    <Icon name="search" size={14} />
    <input bind:this={input} bind:value={q} placeholder={t('new.search')} autocomplete="off" spellcheck="false" />
  </label>
  <div class="list">
    {#each choices as c, i (c.key)}
      {#if c.extra && !choices[i - 1]?.extra && i > 0}<div class="sep" role="separator"></div>{/if}
      <button class="item" class:on={active === i} data-i={i} role="menuitem" tabindex="-1" onmousemove={() => (active = i)} onclick={c.run}>
        <span class="mini"><Icon name={c.icon} size={13} stroke={1.9} /></span>
        <span>{c.label}</span>
      </button>
    {:else}
      <p class="none">{t('new.none')}</p>
    {/each}
  </div>
</div>

<style>
  .picker {
    position: fixed;
    z-index: 90;
    width: 248px;
    display: flex;
    flex-direction: column;
    border-radius: var(--r-xl);
    background: color-mix(in srgb, var(--bg-elev) 88%, transparent);
    backdrop-filter: blur(24px) saturate(1.4);
    -webkit-backdrop-filter: blur(24px) saturate(1.4);
    box-shadow: var(--shadow-md);
    outline: none;
    overflow: hidden;
    animation: menu-in var(--dur-fast) var(--ease-out);
    transform-origin: top right;
  }
  @keyframes menu-in {
    from {
      opacity: 0;
      transform: scale(0.98);
    }
  }
  .find {
    display: flex;
    align-items: center;
    gap: 7px;
    height: 40px;
    padding: 0 12px;
    border-bottom: 1px solid var(--border);
    color: var(--fg-3);
  }
  .find input {
    flex: 1;
    min-width: 0;
    border: 0;
    outline: 0;
    background: transparent;
    font-size: var(--text-md);
    color: var(--fg);
  }
  .find input::placeholder {
    color: var(--fg-3);
  }
  .list {
    max-height: min(540px, calc(100vh - 100px));
    overflow: auto;
    padding: 5px;
  }
  .item {
    width: 100%;
    height: 32px;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0 6px;
    border: 0;
    border-radius: var(--r-sm);
    background: transparent;
    color: var(--fg);
    font-size: var(--text-md);
    text-align: left;
  }
  .mini {
    flex: none;
    width: 22px;
    height: 22px;
    display: grid;
    place-items: center;
    border-radius: 6px;
    background: var(--kind-bg);
    color: var(--kind-fg);
    box-shadow: var(--kind-edge);
  }
  .item.on {
    background: var(--bg-selected);
  }
  .sep {
    height: 1px;
    margin: 5px 6px;
    background: var(--border);
  }
  .none {
    padding: 8px;
    font-size: var(--text-sm);
    color: var(--fg-3);
  }
</style>
