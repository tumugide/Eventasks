import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/svelte';

void createInertiaApp({
    progress: {
        color: 'var(--color-ink)',
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
