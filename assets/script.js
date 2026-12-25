let deliveredFiles = false;
const pendingDeliveries = [];

if ('serviceWorker' in navigator && window.location.hash !== "#dev") {
    window.addEventListener('load', function () {
        navigator.serviceWorker.register('sw.js');
    });

    var hadController = !!navigator.serviceWorker.controller;
    navigator.serviceWorker.addEventListener('controllerchange', function () {
        // don't reload if a file is sitting in Rust's inbox; the update applies next launch
        if (hadController && !deliveredFiles) window.location.reload();
    });
}

// Hands a file to Rust, or buffers it until the wasm has started
async function deliver(name, buffer) {
    deliveredFiles = true;
    if (window.wasmBindings) {
        window.wasmBindings.push_file(name, new Uint8Array(buffer));
    } else {
        pendingDeliveries.push([name, buffer]);
    }
}

// "Open with" on desktop.
// Registered immediately (not after the wasm loads) so a cold-start launch isn't missed.
if ('launchQueue' in window) {
    launchQueue.setConsumer(async (params) => {
        console.info('Launch Queue fired with', params.files.length, 'file(s)');
        if (params.files.length) deliveredFiles = true; // block the reload race early

        for (const handle of params.files) {
            const file = await handle.getFile();
            console.info('Delivering (Open With): ', file.name, file.size);
            await deliver(file.name, await file.arrayBuffer());
        }
    });
}

window.addEventListener('TrunkApplicationStarted', async () => {
    // Flush anything that arrived before the wasm was ready
    for (const [name, buffer] of pendingDeliveries) {
        window.wasmBindings.push_file(name, new Uint8Array(buffer));
    }
    pendingDeliveries.length = 0;

    // "Share to" on Android
    if (new URLSearchParams(location.search).has('shared')) {
        const cache = await caches.open('shared-files');
        const requests = await cache.keys();

        for (const req of requests) {
            const res = await cache.match(req);
            if (res) {
                const name = res.headers.get('X-Filename') || 'shared.csv';
                await deliver(name, await res.arrayBuffer());
            }
            await cache.delete(req);
        }

        history.replaceState(null, '', location.pathname);
    }
});