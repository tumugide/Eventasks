<script lang="ts">
    import { Link, router } from '@inertiajs/svelte';
    import AccountForm from '@/components/AccountForm.svelte';
    import Button from '@/components/Button.svelte';
    import Empty from '@/components/Empty.svelte';
    import Icon from '@/components/Icon.svelte';
    import Section from '@/components/Section.svelte';
    import SourceDot from '@/components/SourceDot.svelte';
    import AppLayout from '@/layouts/AppLayout.svelte';
    import { relativeTime } from '@/lib/dates';
    import { type Account, accountColors } from '@/types';

    let { accounts }: { accounts: Account[] } = $props();

    let editing = $state<number | null>(null);

    const nextColor = $derived(
        accountColors.find((color) => !accounts.some((account) => account.color === color)) ?? 'slate',
    );

    function status(account: Account): string {
        if (account.sync_error) return account.sync_error;
        if (!account.connected) return 'No calendar connected';
        if (!account.synced_at) return 'Waiting for first sync';

        return `Synced ${relativeTime(account.synced_at)}`;
    }

    function remove(account: Account) {
        if (confirm(`Remove ${account.name} and its events?`)) {
            router.delete(`/accounts/${account.id}`, { preserveScroll: true });
        }
    }
</script>

<svelte:head><title>Accounts</title></svelte:head>

<AppLayout>
    <header class="flex flex-col gap-3">
        <Link href="/" class="flex w-fit items-center gap-1 text-sm text-ink-muted hover:text-ink">
            <Icon name="left" /> Today
        </Link>
        <div>
            <h1 class="text-3xl font-semibold tracking-tight">Accounts</h1>
            <p class="mt-1 max-w-xl text-sm text-ink-muted">
                Each account's calendar shows up on Today. Calendars sync every 15 minutes, or whenever you press Sync.
            </p>
        </div>
    </header>

    <div class="grid max-w-2xl gap-10">
        <Section title="Calendars" count={accounts.length}>
            {#if accounts.length}
                <ul class="flex flex-col divide-y divide-line rounded-card border border-line bg-surface">
                    {#each accounts as account (account.id)}
                        <li class="p-4">
                            {#if editing === account.id}
                                <AccountForm {account} onDone={() => (editing = null)} />
                            {:else}
                                <div class="flex items-center gap-3">
                                    <SourceDot tone={account.color} class="size-2.5" />
                                    <div class="min-w-0 flex-1">
                                        <p class="truncate text-sm font-medium">
                                            {account.name}
                                            {#if account.email}<span class="font-normal text-ink-muted">
                                                    · {account.email}</span
                                                >{/if}
                                        </p>
                                        <p
                                            class={[
                                                'truncate text-xs',
                                                account.sync_error ? 'text-danger' : 'text-ink-faint',
                                            ]}
                                        >
                                            {status(account)}
                                        </p>
                                    </div>
                                    <Button onclick={() => (editing = account.id)}>Edit</Button>
                                    <Button variant="danger" onclick={() => remove(account)}>Remove</Button>
                                </div>
                            {/if}
                        </li>
                    {/each}
                </ul>
            {:else}
                <Empty>Add your first account below.</Empty>
            {/if}
        </Section>

        <Section title="Add account">
            <div class="rounded-card border border-line bg-surface p-4">
                <AccountForm color={nextColor} />
            </div>
        </Section>

        <details class="group text-sm text-ink-muted">
            <summary class="cursor-pointer font-medium text-ink">Where do I find a calendar's iCal address?</summary>
            <ul class="mt-3 flex list-disc flex-col gap-2 pl-5">
                <li>
                    <strong class="text-ink">Google</strong>: Calendar settings → pick the calendar → Integrate calendar →
                    <em>Secret address in iCal format</em>.
                </li>
                <li>
                    <strong class="text-ink">Outlook / Microsoft 365</strong>: Settings → Calendar → Shared calendars →
                    Publish a calendar → copy the <em>ICS</em> link.
                </li>
                <li>
                    <strong class="text-ink">iCloud</strong>: Calendar app → share the calendar → Public Calendar → copy
                    the <em>webcal://</em> link.
                </li>
            </ul>
            <p class="mt-3">These addresses are private and stored encrypted. Anyone with one can read that calendar.</p>
        </details>
    </div>
</AppLayout>
