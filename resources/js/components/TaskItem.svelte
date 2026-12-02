<script lang="ts">
    import { router } from '@inertiajs/svelte';
    import Icon from '@/components/Icon.svelte';
    import { addDays, parseDate } from '@/lib/dates';
    import type { Task } from '@/types';

    let { task, date }: { task: Task; date: string } = $props();

    let editing = $state(false);

    const done = $derived(task.completed_at !== null);
    const carriedFrom = $derived(
        task.due_on < date ? parseDate(task.due_on).toLocaleDateString(undefined, { weekday: 'short' }) : null,
    );

    function save(changes: Record<string, string | boolean>) {
        router.patch(`/tasks/${task.id}`, changes, { preserveScroll: true });
    }

    function rename(event: Event & { currentTarget: HTMLInputElement }) {
        editing = false;
        const title = event.currentTarget.value.trim();

        if (title && title !== task.title) save({ title });
    }

    function remove() {
        router.delete(`/tasks/${task.id}`, { preserveScroll: true });
    }
</script>

<li class="group flex min-h-10 items-center gap-3 rounded-lg px-2 hover:bg-sunken">
    <input
        type="checkbox"
        checked={done}
        onchange={() => save({ completed: !done })}
        aria-label={done ? `Reopen ${task.title}` : `Complete ${task.title}`}
        class="grid size-[18px] shrink-0 cursor-pointer appearance-none place-content-center rounded-full border-[1.5px] border-ink-faint transition checked:border-ink checked:bg-ink checked:before:size-1.5 checked:before:rounded-full checked:before:bg-paper checked:before:content-['']"
    />

    {#if editing}
        <!-- svelte-ignore a11y_autofocus -->
        <input
            value={task.title}
            autofocus
            aria-label="Task title"
            onblur={rename}
            onkeydown={(event) => {
                if (event.key === 'Enter') event.currentTarget.blur();
                if (event.key === 'Escape') editing = false;
            }}
            class="h-8 min-w-0 flex-1 bg-transparent text-sm focus:outline-none"
        />
    {:else}
        <button
            type="button"
            ondblclick={() => (editing = true)}
            onkeydown={(event) => event.key === 'Enter' && (editing = true)}
            title="Double-click to rename"
            class={['min-w-0 flex-1 truncate py-2 text-left text-sm', done && 'text-ink-faint line-through']}
        >
            {task.title}
        </button>
    {/if}

    {#if carriedFrom}<span class="shrink-0 text-[11px] text-ink-faint">from {carriedFrom}</span>{/if}

    <div class="flex shrink-0 items-center opacity-0 transition group-focus-within:opacity-100 group-hover:opacity-100">
        {#if !done}
            <button
                type="button"
                onclick={() => save({ due_on: addDays(date, 1) })}
                class="grid size-7 place-items-center rounded-md text-ink-muted hover:bg-line hover:text-ink"
                title="Move to tomorrow"
                aria-label={`Move ${task.title} to tomorrow`}
            >
                <Icon name="arrow" />
            </button>
        {/if}
        <button
            type="button"
            onclick={remove}
            class="grid size-7 place-items-center rounded-md text-ink-muted hover:bg-line hover:text-danger"
            aria-label={`Delete ${task.title}`}
        >
            <Icon name="close" />
        </button>
    </div>
</li>
