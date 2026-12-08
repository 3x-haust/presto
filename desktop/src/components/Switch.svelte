<script lang="ts">
  let { checked = $bindable(false), disabled = false, label = '', onchange }: { checked?: boolean; disabled?: boolean; label?: string; onchange?: (v: boolean) => void } = $props();
</script>

<button
  type="button"
  role="switch"
  aria-checked={checked}
  aria-label={label}
  class="switch"
  class:on={checked}
  {disabled}
  onclick={() => {
    if (onchange) onchange(!checked);
    else checked = !checked;
  }}><span></span></button
>

<style>
  .switch {
    position: relative;
    width: 34px;
    height: 20px;
    flex: none;
    padding: 0;
    border: 0;
    border-radius: var(--r-full);
    background: var(--border-strong);
    transition: background var(--dur) var(--ease);
  }
  .switch span {
    position: absolute;
    top: 2px;
    left: 2px;
    width: 16px;
    height: 16px;
    border-radius: var(--r-full);
    background: #fff;
    box-shadow: 0 1px 3px rgba(0, 0, 0, 0.25);
    transition: transform var(--dur) var(--ease);
  }
  .on {
    background: var(--fg);
  }
  .on span {
    background: var(--bg);
  }
  .on span {
    transform: translateX(14px);
  }
  .switch:disabled {
    opacity: 0.4;
  }
</style>
