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
    padding: 2px;
    border-radius: var(--r-md);
    background: var(--bg-sunken);
  }
  button {
    height: 26px;
    padding: 0 var(--sp-3);
    border: 0;
    border-radius: var(--r-sm);
    background: transparent;
    color: var(--fg-2);
    font-size: var(--text-sm);
    font-weight: var(--w-medium);
    transition:
      background var(--dur-fast) var(--ease),
      color var(--dur-fast) var(--ease);
  }
  .sm button {
    height: 22px;
    padding: 0 var(--sp-2);
    font-size: var(--text-sm);
  }
  button:hover {
    color: var(--fg);
  }
  .active {
    background: var(--bg-elev);
    color: var(--fg);
    box-shadow:
      0 0 0 0.5px var(--border-strong),
      0 1px 2px rgba(0, 0, 0, 0.06);
  }
</style>
