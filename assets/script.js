let deliveredFiles = false;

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

async function deliver(name, buffer) {
    deliveredFiles = true;
    window.wasmBindings.push_file(name, new Uint8Array(buffer));
}

window.addEventListener('TrunkApplicationStarted', async () => {
    // "Open with" on desktop
    if ('launchQueue' in window) {
        launchQueue.setConsumer(async (params) => {
            console.info('Launch Queue: ', params);
            for (const handle of params.files) {
                const file = await handle.getFile();
                console.info('Delivering (Open With): ', file.name, file.size);
                deliver(file.name, await file.arrayBuffer());
            }
        });
    }

    // "Share to" on Andriod
    if (new URLSearchParams(location.search).has('shared')) {
        const cache = await caches.open('shared-files');
        const requests = await cache.keys();

        for (const req of requests) {
            const res = await cache.match(req);
            if (res) {
                const name = res.headers.get('X-Filename') || 'shared.csv';
                deliver(name, await res.arrayBuffer());
            }
            await cache.delete(req);
        }

        history.replaceState(null, '', location.pathname);
    }
});