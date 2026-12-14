<script lang="ts">
  import ItemIcon from '../components/ItemIcon.svelte';
  import { api } from '../lib/api';
  import { t } from '../lib/i18n';
  import { app, refreshItems, toastError } from '../lib/state.svelte';

  const chosen = $derived(app.items.filter((i) => app.picked.includes(i.id)));
  const allFav = $derived(chosen.length > 0 && chosen.every((i) => i.favorite));

  async function favorite() {
    try {
      await api.itemsFavorite([...app.picked], !allFav);
      await refreshItems();
    } catch (e) {
      toastError(e);
    }
  }
</script>

<div class="picked">
  <div class="stack" aria-hidden="true">
    {#each chosen.slice(0, 3) as item, i (item.id)}
      <span class="card" style="--i:{i}; --n:{Math.min(3, chosen.length)}"><ItemIcon type={item.type} title={item.title} sites={item.sites} size={44} /></span>
    {/each}
  </div>
  <h2>{t('pick.count', { n: chosen.length })}</h2>
  <p>{t('pick.hint')}</p>
  <button class="btn danger" onclick={() => (app.askDelete = [...app.picked])}>{t('pick.delete', { n: chosen.length })}</button>
  <div class="more">
    <button class="btn link" onclick={favorite}>{allFav ? t('pick.unfavorite') : t('pick.favorite')}</button>
    <span aria-hidden="true">·</span>
    <button class="btn link" onclick={() => (app.picked = [])}>{t('pick.clear')}</button>
  </div>
</div>

<style>
  .picked {
    height: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--sp-2);
    padding: var(--sp-6);
    text-align: center;
  }
  .stack {
    position: relative;
    width: 96px;
    height: 64px;
    margin-bottom: var(--sp-3);
  }
  .card {
    position: absolute;
    left: 50%;
    top: 50%;
    display: grid;
    padding: 4px;
    border-radius: var(--r-lg);
    background: var(--bg-panel);
    box-shadow: 0 0 0 1px var(--border), 0 4px 12px -6px rgba(0, 0, 0, 0.3);
    transform: translate(calc(-50% + (var(--i) - (var(--n) - 1) / 2) * 22px), -50%) rotate(calc((var(--i) - (var(--n) - 1) / 2) * 8deg));
    z-index: calc(3 - var(--i));
  }
  h2 {
    margin: 0;
    font-size: var(--text-lg);
    font-weight: var(--w-semibold);
  }
  p {
    margin: 0 0 var(--sp-3);
    font-size: var(--text-sm);
    color: var(--fg-2);
  }
  .more {
    display: flex;
    align-items: center;
    gap: var(--sp-1);
    color: var(--fg-3);
  }
</style>
