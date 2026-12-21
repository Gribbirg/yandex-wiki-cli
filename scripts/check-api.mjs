import { readFile } from 'node:fs/promises';
import { join } from 'node:path';

const index = 'https://yandex.ru/support/wiki/ru/api-ref/';
const args = process.argv.slice(2);
if (args.length && (args.length !== 2 || args[0] !== '--cache' || !args[1])) {
    console.error('Usage: node scripts/check-api.mjs [--cache DIRECTORY]');
    process.exit(2);
}

async function load(url) {
    if (args[1]) {
        const name = url === index ? 'index' : url.split('/').at(-1);
        return readFile(join(args[1], name + '.html'), 'utf8');
    }
    const response = await fetch(url, { signal: AbortSignal.timeout(30000) });
    if (!response.ok) throw new Error('HTTP ' + response.status);
    return response.text();
}

function parseRequest(html) {
    const request = html.match(/<h2 id="request">([\s\S]*?)<h2 id="responses">/)?.[1];
    const method = request?.match(/class="openapi__method">([A-Z]+)</)?.[1];
    const path = request?.match(/https:\/\/api\.wiki\.yandex\.net(\/[^<\s]+)/)?.[1];
    if (!method || !path) throw new Error('Cannot parse the documented request');

    function fields(id) {
        const section = request.split('<h3 id="' + id + '">')[1]?.split('<h3')[0];
        const names = [], required = [];
        if (section) {
            for (const match of section.matchAll(/<em class="([^"]*\bjson-schema-property\b[^"]*)">([^<]+)<\/em>/g)) {
                names.push(match[2]);
                if (match[1].includes('json-schema-required')) required.push(match[2]);
            }
            if (!names.length) throw new Error('Cannot parse ' + id + ' parameters');
        }
        return [names, required];
    }
    const [query, required_query] = fields('query-parameters');
    // Nullable invite requests reference a separate schema in the request section.
    const [body, required_body] = fields(request.includes('id="entity-ActivatePageInviteRequest"')
        ? 'entity-ActivatePageInviteRequest' : 'body');
    return { method, path, query, required_query, body, required_body };
}

function report(message) {
    console.error(message);
    process.exitCode = 1;
}

function compare(operation, request) {
    for (const [key, expected] of Object.entries(request)) {
        const actual = operation[key] ?? [];
        const format = value => JSON.stringify(Array.isArray(value) ? value.toSorted() : value);
        if (format(actual) !== format(expected)) {
            report(operation.command + ' ' + key + ': catalog ' + format(actual)
                + ', documentation ' + format(expected) + ' (' + operation.docs + ')');
        }
    }
}

async function check() {
    const operations = JSON.parse(await readFile(new URL('../src/operations.json', import.meta.url), 'utf8'));
    const catalog = new Map();
    for (const operation of operations) {
        if (catalog.has(operation.docs)) report('Duplicate catalog URL: ' + operation.docs);
        catalog.set(operation.docs, operation);
    }

    // The full navigation tree is embedded as JSON in the reference index.
    const html = await load(index);
    const links = new Set();
    for (const match of html.matchAll(/"href"\s*:\s*"ru\/api-ref\/([\w-]+\/[\w-]+)"/g)) {
        links.add(index + match[1]);
    }
    if (!links.size) throw new Error('No method links found in the reference index');
    for (const url of catalog.keys()) {
        if (!links.has(url)) report('Missing from documentation index: ' + url);
    }

    const pending = links.values();
    async function worker() {
        for (const url of pending) {
            const operation = catalog.get(url);
            if (!operation) report('Missing from catalog: ' + url);
            try {
                const request = parseRequest(await load(url));
                if (operation) compare(operation, request);
            } catch (error) {
                report(url + ': ' + error.message);
            }
        }
    }
    await Promise.all(Array.from({ length: 4 }, worker));
    if (!process.exitCode) console.log('Verified URLs, methods, paths, query parameters and top-level JSON fields for ' + links.size + ' operations.');
}

check().catch(error => report('API check failed for ' + index + ': ' + error.message));
