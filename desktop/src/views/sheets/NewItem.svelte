<script lang="ts">
  import Modal from '../../components/Modal.svelte';
  import ItemIcon from '../../components/ItemIcon.svelte';
  import { KINDS } from '../../lib/kinds';
  import { t, typeName } from '../../lib/i18n';
  import { app } from '../../lib/state.svelte';

  let { onclose }: { onclose: () => void } = $props();

  function pick(type: string) {
    onclose();
    app.page = { kind: 'items' };
    app.editing = { id: null, type };
    app.compactPane = 'detail';
  }
</script>

<Modal title={t('edit.pickType')} {onclose} width={520}>
  <div class="grid">
    {#each KINDS as k, i}
      <button class="kind" style="--i:{i}" onclick={() => pick(k.type)}>
        <ItemIcon type={k.type} size={36} />
        <span>{typeName(k.type)}</span>
      </button>
    {/each}
  </div>
</Modal>

<style>
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(140px, 1fr));
    gap: var(--sp-2);
  }
  .kind {
    display: flex;
    align-items: center;
    gap: var(--sp-3);
    padding: var(--sp-2) var(--sp-3);
    border: 0;
    border-radius: var(--r-lg);
    background: transparent;
    color: var(--fg);
    text-align: left;
    font-weight: var(--w-medium);
    animation: rise var(--dur-slow) var(--ease-out) both;
    animation-delay: calc(var(--i) * 18ms);
    transition: background var(--dur-fast) var(--ease);
  }
  .kind:hover {
    background: var(--bg-hover);
  }
</style>
