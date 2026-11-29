<script lang="ts">
  import type { Snippet } from "svelte";
  import Icon from "./Icon.svelte";

  const { title, children }: { title: string; children?: Snippet } = $props();
</script>

<div class="sheet px-6 py-12 text-center">
  <Icon name="book" size={40} class="mx-auto mb-3 text-ink-soft" />
  <h2 class="text-xl font-bold">{title}</h2>
  {#if children}
    <div class="mx-auto mt-2 max-w-md text-ink-soft">
      {@render children()}
    </div>
  {/if}
</div>
