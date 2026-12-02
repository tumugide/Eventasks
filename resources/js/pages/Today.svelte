<script lang="ts">
    import { Deferred, Link, router } from '@inertiajs/svelte';
    import AccountLegend from '@/components/AccountLegend.svelte';
    import AgendaItem from '@/components/AgendaItem.svelte';
    import Button from '@/components/Button.svelte';
    import Empty from '@/components/Empty.svelte';
    import EventDetails from '@/components/EventDetails.svelte';
    import EventForm from '@/components/EventForm.svelte';
    import Icon from '@/components/Icon.svelte';
    import IssuePanel from '@/components/IssuePanel.svelte';
    import Modal from '@/components/Modal.svelte';
    import Section from '@/components/Section.svelte';
    import TaskComposer from '@/components/TaskComposer.svelte';
    import TaskItem from '@/components/TaskItem.svelte';
    import WeekStrip from '@/components/WeekStrip.svelte';
    import AppLayout from '@/layouts/AppLayout.svelte';
    import { addDays, parseDate } from '@/lib/dates';
    import type { Account, AgendaEvent, IssueFeed, Task, Tracker } from '@/types';

    type Props = {
        date: string;
        today: string;
        tasks: Task[];
        events: AgendaEvent[];
        accounts: Account[];
        issues?: Record<Tracker, IssueFeed>;
    };

    let { date, today, tasks, events, accounts, issues }: Props = $props();

    let syncing = $state(false);
    let dialog = $state<{ mode: 'view' | 'edit'; event: AgendaEvent } | { mode: 'create' } | null>(null);

    const parsed = $derived(parseDate(date));
    const eyebrow = $derived(
        date === today
            ? 'Today'
            : date === addDays(today, 1)
              ? 'Tomorrow'
              : date === addDays(today, -1)
                ? 'Yesterday'
                : parsed.toLocaleDateString(undefined, { year: 'numeric' }),
    );
    const accountsById = $derived(new Map(accounts.map((account) => [account.id, account])));
    const openTasks = $derived(tasks.filter((task) => task.completed_at === null).length);
    const hasCalendars = $derived(accounts.some((account) => account.connected));
    const writableAccounts = $derived(accounts.filter((account) => account.writable));
    const closeDialog = () => (dialog = null);

    function sync() {
        router.post(
            '/calendar-syncs',
            {},
            {
                preserveScroll: true,
                onStart: () => (syncing = true),
                onFinish: () => (syncing = false),
            },
        );
    }
</script>

<svelte:head>
    <title>{parsed.toLocaleDateString(undefined, { weekday: 'long', month: 'short', day: 'numeric' })}</title>
</svelte:head>

<AppLayout>
    <header class="flex flex-wrap items-end justify-between gap-4">
        <div>
            <p class="text-sm font-medium text-ink-muted">{eyebrow}</p>
            <h1 class="text-3xl font-semibold tracking-tight">
                {parsed.toLocaleDateString(undefined, { weekday: 'long', month: 'long', day: 'numeric' })}
            </h1>
        </div>

        <div class="flex items-center gap-1">
            {#if date !== today}
                <Link href="/" class="inline-flex h-8 items-center rounded-lg px-3 text-sm font-medium hover:bg-sunken">
                    Back to today
                </Link>
            {/if}
            {#if hasCalendars}
                <Button onclick={sync} disabled={syncing}>
                    <Icon name="refresh" class={syncing ? 'animate-spin' : ''} />
                    {syncing ? 'Syncing' : 'Sync'}
                </Button>
            {/if}
            <Link
                href="/accounts"
                class="inline-flex h-8 items-center gap-1.5 rounded-lg px-3 text-sm font-medium text-ink-muted hover:bg-sunken hover:text-ink"
            >
                <Icon name="settings" />
                Accounts
            </Link>
        </div>
    </header>

    <WeekStrip {date} {today} />

    <div class="grid gap-10 md:grid-cols-[minmax(0,1.15fr)_minmax(0,1fr)] md:gap-12">
        <Section title="Schedule" count={events.length}>
            {#snippet action()}
                {#if writableAccounts.length}
                    <Button onclick={() => (dialog = { mode: 'create' })}>+ New event</Button>
                {/if}
            {/snippet}

            {#if events.length}
                <ol class="flex flex-col">
                    {#each events as event (event.id)}
                        <AgendaItem
                            {event}
                            account={accountsById.get(event.account_id)}
                            onselect={() => (dialog = { mode: 'view', event })}
                        />
                    {/each}
                </ol>
            {:else if hasCalendars}
                <Empty>Nothing scheduled.</Empty>
            {:else}
                <Empty>
                    No calendars yet. <Link href="/accounts" class="font-medium text-ink underline">Connect one</Link>
                </Empty>
            {/if}

            <AccountLegend {accounts} />
        </Section>

        <div class="flex flex-col gap-10">
            <Section title="Tasks" count={openTasks}>
                <TaskComposer {date} />

                {#if tasks.length}
                    <ul class="flex flex-col">
                        {#each tasks as task (task.id)}
                            <TaskItem {task} {date} />
                        {/each}
                    </ul>
                {/if}
            </Section>

            <Section title="Issues">
                <Deferred data="issues">
                    {#snippet fallback()}
                        <div class="flex flex-col gap-2" aria-busy="true" aria-label="Loading issues">
                            {#each [0, 1, 2] as row (row)}
                                <div class="h-8 animate-pulse rounded-lg bg-sunken"></div>
                            {/each}
                        </div>
                    {/snippet}

                    {#if issues}<IssuePanel feeds={issues} />{/if}
                </Deferred>
            </Section>
        </div>
    </div>

    <Modal open={dialog !== null} label="Event" onclose={closeDialog}>
        {#if dialog?.mode === 'create'}
            <h2 class="text-lg font-semibold tracking-tight">New event</h2>
            <EventForm accounts={writableAccounts} {date} {today} onDone={closeDialog} />
        {:else if dialog?.mode === 'edit'}
            <h2 class="text-lg font-semibold tracking-tight">Edit event</h2>
            <EventForm event={dialog.event} accounts={writableAccounts} {date} {today} onDone={closeDialog} />
        {:else if dialog?.mode === 'view'}
            {@const event = dialog.event}
            <EventDetails
                {event}
                account={accountsById.get(event.account_id)}
                onEdit={() => (dialog = { mode: 'edit', event })}
                onDone={closeDialog}
            />
        {/if}
    </Modal>
</AppLayout>
