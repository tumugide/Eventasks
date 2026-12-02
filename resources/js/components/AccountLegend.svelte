<script lang="ts">
    import { Link } from '@inertiajs/svelte';
    import SourceDot from '@/components/SourceDot.svelte';
    import type { Account } from '@/types';

    let { accounts }: { accounts: Account[] } = $props();
</script>

<ul class="flex flex-wrap gap-x-4 gap-y-1.5 px-2 pt-2">
    {#each accounts as account (account.id)}
        <li>
            <Link
                href="/accounts"
                class={[
                    'flex items-center gap-1.5 text-xs',
                    account.connected ? 'text-ink-muted hover:text-ink' : 'text-ink-faint',
                ]}
                title={account.sync_error ?? (account.connected ? account.email : 'Not connected')}
            >
                <SourceDot tone={account.color} class={account.connected ? '' : 'opacity-40'} />
                {account.name}
                {#if account.sync_error}<span class="text-danger">!</span>{/if}
            </Link>
        </li>
    {/each}
</ul>
