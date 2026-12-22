import { expect } from 'vitest';

interface Spec {
    servers: { url: string }[];
    paths: Record<string, Record<string, unknown>>;
}

/**
 * Calls every method of a client against a fake server that only knows the paths of the API description.
 * Fails when a method uses a path that does not exist, and when an operation has no method.
 */
export async function covers(spec: Spec, leftOut: string[], run: (fetch: typeof globalThis.fetch) => Promise<unknown>[]) {
    const base = new URL(spec.servers[0]?.url ?? '').pathname.replace(/\/$/, '');
    const operations = Object.entries(spec.paths).flatMap(([path, item]) =>
        Object.entries(item).flatMap(([method, operation]) => {
            const id = (operation as { operationId?: string }).operationId;
            if (!id) return [];
            const query = [...((operation as { parameters?: { in?: string; name?: string }[] }).parameters ?? [])].filter((p) => p.in === 'query').map((p) => p.name);
            return [{ id, method: method.toUpperCase(), pattern: new RegExp(`^${base}${path.replace(/\{\w+\}/g, '[^/]+')}$`), literal: !path.includes('{'), query }];
        }),
    );
    // `/devices/pair` before `/devices/{id}`.
    operations.sort((a, b) => Number(b.literal) - Number(a.literal));
    const called = new Set<string>();
    const wrong: string[] = [];
    const fake = (async (input: string, init: RequestInit) => {
        const url = new URL(input);
        const hit = operations.find((o) => o.method === init.method && o.pattern.test(url.pathname));
        if (hit) called.add(hit.id);
        else wrong.push(`${init.method} ${url.pathname}`);
        for (const name of url.searchParams.keys()) if (hit && !hit.query.includes(name)) wrong.push(`${hit.id}?${name}`);
        return new Response(JSON.stringify({ project: 'prj_1', app: 'demo' }), { headers: { 'content-type': 'application/json' } });
    }) as unknown as typeof globalThis.fetch;
    await Promise.all(run(fake));
    expect(wrong).toEqual([]);
    expect(operations.map((o) => o.id).filter((id) => !called.has(id)).sort()).toEqual([...leftOut].sort());
}

/** Answers with the given bodies in order and remembers the addresses. */
export function pages(...bodies: unknown[]) {
    const urls: string[] = [];
    const fetch = (async (input: string) => {
        urls.push(new URL(input).search);
        return new Response(JSON.stringify(bodies[urls.length - 1]), { status: 200 });
    }) as unknown as typeof globalThis.fetch;
    return { urls, fetch };
}

export async function collect<T>(items: AsyncIterable<T>): Promise<T[]> {
    const all: T[] = [];
    for await (const item of items) all.push(item);
    return all;
}
