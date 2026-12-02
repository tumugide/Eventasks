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

    type Props = { accounts: Account[]; providers: { google: boolean; microsoft: boolean } };

    let { accounts, providers }: Props = $props();

    let editing = $state<number | null>(null);

    const nextColor = $derived(
        accountColors.find((color) => !accounts.some((account) => account.color === color)) ?? 'slate',
    );

    const sources = { ics: 'iCal link · read-only', google: 'Google · can edit', microsoft: 'Outlook · can edit' };

    function status(account: Account): string {
        if (account.sync_error) return account.sync_error;
        if (!account.connected) return 'No calendar connected';

        const synced = account.synced_at ? `synced ${relativeTime(account.synced_at)}` : 'waiting for first sync';

        return `${sources[account.provider]} · ${synced}`;
    }

    function disconnect(account: Account) {
        if (confirm(`Disconnect ${account.name}? Its events will disappear from Today until you connect it again.`)) {
            router.delete(`/accounts/${account.id}/connection`, { preserveScroll: true });
        }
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
                                    {#if account.writable}
                                        <Button onclick={() => disconnect(account)}>Disconnect</Button>
                                    {/if}
                                    <Button onclick={() => (editing = account.id)}>Edit</Button>
                                    <Button variant="danger" onclick={() => remove(account)}>Remove</Button>
                                </div>
                                {#if !account.writable && (providers.google || providers.microsoft)}
                                    <p class="mt-2 flex items-center gap-1 pl-[22px] text-xs text-ink-muted">
                                        Sign in to add and edit events:
                                        {#if providers.google}
                                            <a
                                                href={`/accounts/${account.id}/connect/google`}
                                                class="rounded-md px-1.5 py-0.5 font-medium text-ink hover:bg-sunken"
                                                >Google</a
                                            >
                                        {/if}
                                        {#if providers.microsoft}
                                            <a
                                                href={`/accounts/${account.id}/connect/microsoft`}
                                                class="rounded-md px-1.5 py-0.5 font-medium text-ink hover:bg-sunken"
                                                >Microsoft</a
                                            >
                                        {/if}
                                    </p>
                                {/if}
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
            <summary class="cursor-pointer font-medium text-ink">Read-only or editable?</summary>
            <p class="mt-3">
                Sign in with Google or Microsoft to add and edit events here. Other calendars, like iCloud, connect
                read-only through their iCal address.
            </p>
            {#if !providers.google || !providers.microsoft}
                <p class="mt-3">
                    To turn on sign-in, register an OAuth app and put its client ID and secret in <code>.env</code> as
                    <code>GOOGLE_CLIENT_ID</code>/<code>GOOGLE_CLIENT_SECRET</code> or
                    <code>MICROSOFT_CLIENT_ID</code>/<code>MICROSOFT_CLIENT_SECRET</code>. Its redirect URL is
                    <code>http://localhost:8000/auth/google/callback</code> (or <code>…/microsoft/callback</code>).
                </p>
            {/if}
            <p class="mt-4 font-medium text-ink">Where do I find a calendar's iCal address?</p>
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
