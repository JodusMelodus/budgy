// We disable caching during development so that we always view the latest version.
if ('serviceWorker' in navigator && window.location.hash !== "#dev") {
    window.addEventListener('load', function () {
        navigator.serviceWorker.register('sw.js');
    });

    // Reload once when a new worker takes control (not on the very first visit)
    var hadController = !!navigator.serviceWorker.controller;
    navigator.serviceWorker.addEventListener('controllerchange', function () {
        if (hadController) window.location.reload();
    });
}

async function deliver(name, buffer) {
    window.wasmBindings.push_file(name, new Uint8Array(buffer));
}

window.addEventListener('TrunkApplicationStarted', async () => {
    // "Open with" on desktop
    if ('launchQueue' in window) {
        launchQueue.setConsumer(async (params) => {
            for (const handle of params.files) {
                const file = await handle.getFile();
                deliver(file.name, await file.arrayBuffer());
            }
        });
    }

    // "Share to" on Andriod
    if (new URLSearchParams(location.search).has('shared')) {
        const cache = await caches.open('shared-files');
        const res = await cache.match('shared');
        if (res) {
            deliver(res.headers.get('X-Filename') || 'shared.csv', await res.arrayBuffer());
            await cache.delete('shared');
        }
        history.replaceState(null, '', location.pathname);
    }
});