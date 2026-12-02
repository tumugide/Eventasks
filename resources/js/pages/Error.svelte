<script lang="ts">
    import { Link } from '@inertiajs/svelte';
    import AppLayout from '@/layouts/AppLayout.svelte';

    let { error }: { error: { status: number; message: string } } = $props();
</script>

<svelte:head><title>{error.status}</title></svelte:head>

<AppLayout>
    <div class="flex flex-1 flex-col items-center justify-center gap-3 text-center">
        <p class="text-sm font-medium text-ink-faint tabular-nums">{error.status}</p>
        <h1 class="text-2xl font-semibold tracking-tight">{error.message}</h1>
        <Link href="/" class="text-sm text-ink-muted underline hover:text-ink">Back to today</Link>
    </div>
</AppLayout>
