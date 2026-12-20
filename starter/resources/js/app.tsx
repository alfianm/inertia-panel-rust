import '../css/app.css';
import 'inertia-panel/style.css';
import { createInertiaApp, router, type ResolvedComponent } from '@inertiajs/react';
import { resolvePanelPage } from 'inertia-panel';

void createInertiaApp({
    serverHead: true,
    // An explicit resolve turns off the @inertiajs/vite page resolver, so ./pages is globbed here.
    resolve: async (name) => {
        const panelPage = resolvePanelPage(name);
        if (panelPage) {
            return panelPage;
        }

        const pages = import.meta.glob<{ default: ResolvedComponent }>('./pages/**/*.tsx');
        const page = pages[`./pages/${name}.tsx`];
        if (!page) {
            throw new Error(`Page not found: ${name}`);
        }

        return (await page()).default;
    },
    progress: {
        color: '#2c5cc5',
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
