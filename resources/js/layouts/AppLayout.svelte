<script lang="ts">
    import type { Snippet } from 'svelte';
    import Toast from '@/components/Toast.svelte';

    let { children }: { children: Snippet } = $props();
</script>

<main class="mx-auto flex min-h-screen w-full max-w-5xl flex-col gap-8 px-5 py-8 sm:px-8 sm:py-12">
    {@render children()}
</main>

<Toast />
