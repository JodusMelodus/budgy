let deliveredFiles = false;
let wasmReady = false;
const pendingDeliveries = [];
const launchBatch = [];
let launchBatchTimer;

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

// Hands a file to Rust, or buffers it until the wasm has finished starting
async function deliver(name, buffer) {
    deliveredFiles = true;
    if (wasmReady) {
        window.wasmBindings.push_file(name, new Uint8Array(buffer));
    } else {
        pendingDeliveries.push([name, buffer]);
    }
}

// "Open with" on desktop, registered immediately for cold starts
if ('launchQueue' in window) {
    launchQueue.setConsumer(async (params) => {
        console.info('Launch Queue fired with', params, 'file(s)');
        if (params.files.length) deliveredFiles = true;

        for (const handle of params.files) {
            const file = await handle.getFile();
            console.info('Delivering (Open With): ', file.name, file.size);
            launchBatch.push([file.name, await file.arrayBuffer()]);
        }

        clearTimeout(launchBatchTimer);
        launchBatchTimer = setTimeout(async () => {
            const batch = launchBatch.splice(0);
            for (const [name, buffer] of batch) {
                await deliver(name, buffer);
            }
        }, 250);
    });
}

window.addEventListener('TrunkApplicationStarted', async () => {
    wasmReady = true;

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