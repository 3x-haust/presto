<script lang="ts" generics="T extends string | number">
  let { options, value = $bindable(), onchange, size = 'md' }: { options: { value: T; label: string }[]; value: T; onchange?: (v: T) => void; size?: 'md' | 'sm' } = $props();
</script>

<div class="seg {size}" role="radiogroup">
  {#each options as o (o.value)}
    <button
      type="button"
      role="radio"
      aria-checked={value === o.value}
      class:active={value === o.value}
      onclick={() => {
        value = o.value;
        onchange?.(o.value);
      }}>{o.label}</button
    >
  {/each}
</div>

<style>
  .seg {
    display: inline-flex;
    flex-wrap: wrap;
    gap: 2px;
    padding: 3px;
    border-radius: var(--r-lg);
    background: var(--bg-sunken);
  }
  button {
    min-width: 56px;
    height: 30px;
    padding: 0 var(--sp-4);
    border: 0;
    border-radius: var(--r-md);
    background: transparent;
    color: var(--fg-2);
    font-size: 13.5px;
    font-weight: var(--w-medium);
    transition:
      background var(--dur-fast) var(--ease),
      color var(--dur-fast) var(--ease),
      box-shadow var(--dur-fast) var(--ease);
  }
  .sm button {
    min-width: 48px;
    height: 28px;
    padding: 0 var(--sp-3);
  }
  button:hover:not(.active) {
    color: var(--fg);
  }
  .active {
    background: var(--bg-elev);
    color: var(--fg);
    box-shadow:
      0 0 0 0.5px var(--border-strong),
      var(--shadow-sm);
  }
  @media (prefers-color-scheme: dark) {
    .seg {
      background: rgba(255, 255, 255, 0.05);
    }
    .active {
      background: rgba(255, 255, 255, 0.12);
      box-shadow: var(--shadow-sm);
    }
  }
</style>
