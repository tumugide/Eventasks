<script lang="ts">
    import { Link } from '@inertiajs/svelte';
    import Icon from '@/components/Icon.svelte';
    import { addDays, parseDate, weekOf } from '@/lib/dates';

    let { date, today }: { date: string; today: string } = $props();

    const days = $derived(weekOf(date));
    const href = (day: string) => (day === today ? '/' : `/?date=${day}`);
</script>

<nav class="flex items-center gap-1" aria-label="Week">
    <Link
        href={href(addDays(date, -7))}
        class="grid size-9 place-items-center rounded-lg text-ink-muted hover:bg-sunken hover:text-ink"
        aria-label="Previous week"
    >
        <Icon name="left" />
    </Link>

    <ol class="grid flex-1 grid-cols-7 gap-1">
        {#each days as day (day)}
            {@const parsed = parseDate(day)}
            <li>
                <Link
                    href={href(day)}
                    prefetch
                    aria-current={day === date ? 'date' : undefined}
                    class={[
                        'flex flex-col items-center gap-0.5 rounded-xl py-2 transition',
                        day === date ? 'bg-ink text-paper' : 'hover:bg-sunken',
                    ]}
                >
                    <span class={['text-[11px] font-medium uppercase', day === date ? 'opacity-70' : 'text-ink-faint']}>
                        {parsed.toLocaleDateString(undefined, { weekday: 'short' })}
                    </span>
                    <span class="text-sm font-semibold tabular-nums">{parsed.getDate()}</span>
                    <span
                        class={['size-1 rounded-full', day === today ? (day === date ? 'bg-paper' : 'bg-ink') : '']}
                        aria-hidden="true"
                    ></span>
                </Link>
            </li>
        {/each}
    </ol>

    <Link
        href={href(addDays(date, 7))}
        class="grid size-9 place-items-center rounded-lg text-ink-muted hover:bg-sunken hover:text-ink"
        aria-label="Next week"
    >
        <Icon name="right" />
    </Link>
</nav>
