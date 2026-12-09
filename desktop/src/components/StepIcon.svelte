<script lang="ts">
  import Icon from './Icon.svelte';
  let { name, size = 64 }: { name: string; size?: number } = $props();
</script>

<span class="step" style="--s:{size}px" aria-hidden="true">
  <Icon {name} size={Math.round(size * 0.5)} stroke={2} />
</span>

<style>
  .step {
    flex: none;
    width: var(--s);
    height: var(--s);
    display: grid;
    place-items: center;
    border-radius: calc(var(--s) * 0.26);
    color: var(--kind-fg);
    background: var(--kind-bg);
    box-shadow:
      var(--kind-edge),
      0 14px 30px -14px rgba(0, 0, 0, 0.35);
  }
</style>
