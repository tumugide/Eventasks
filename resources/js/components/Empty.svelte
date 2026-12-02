<script lang="ts">
    import type { Snippet } from 'svelte';

    let { children }: { children: Snippet } = $props();
</script>

<p class="rounded-card border border-dashed border-line px-4 py-6 text-center text-sm text-ink-muted">
    {@render children()}
</p>
