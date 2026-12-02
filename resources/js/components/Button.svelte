<script lang="ts">
    import type { Snippet } from 'svelte';
    import type { HTMLButtonAttributes } from 'svelte/elements';

    type Props = HTMLButtonAttributes & {
        variant?: 'primary' | 'quiet' | 'danger';
        children: Snippet;
    };

    let { variant = 'quiet', type = 'button', class: className, children, ...rest }: Props = $props();

    const variants = {
        primary: 'bg-ink text-paper hover:opacity-85',
        quiet: 'text-ink-muted hover:bg-sunken hover:text-ink',
        danger: 'text-danger hover:bg-danger/10',
    };
</script>

<button
    {type}
    class={[
        'inline-flex h-8 shrink-0 items-center justify-center gap-1.5 rounded-lg px-3 text-sm font-medium transition',
        'disabled:pointer-events-none disabled:opacity-50',
        variants[variant],
        className,
    ]}
    {...rest}
>
    {@render children()}
</button>
