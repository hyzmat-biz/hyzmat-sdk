import type { RequestOptions } from '@hyzmat/core';
import type { operations, webhooks } from './schema.js';

type Asked<K extends keyof operations> = NonNullable<operations[K]['parameters']['query']>;
/** Several ids may be a list; they are sent with commas between them. */
type Query<K extends keyof operations> = { [P in keyof Asked<K>]: P extends 'ids' ? string | readonly string[] : Asked<K>[P] };

export type ListProducts = Query<'listProducts'>;
export type ListProductGroups = Query<'listProductGroups'>;
export type ListCategories = Query<'listCategories'>;
export type ListCustomers = Query<'listCustomers'>;
export type ListStock = Query<'listStock'>;
export type ListSales = Query<'listSales'>;
export type ListRefunds = Query<'listRefunds'>;
export type ListOrders = Query<'listOrders'>;
export type ListChanges = Query<'listChanges'>;
export type ListCommands = Query<'listCommands'>;
export type ListLinks = Query<'listLinks'>;

/** One page of a list. Null in `next_cursor`: this was the last one. */
export interface Page<T> {
    data: T[];
    next_cursor: string | null;
}

/** Everything Hyzmat POS can send to your webhook. Switch on `event`. */
export type WebhookEvent = {
    [K in keyof webhooks]: webhooks[K] extends { post: { requestBody: { content: { 'application/json': infer B } } } } ? B : never;
}[keyof webhooks];

export interface WriteOptions extends RequestOptions {
    /** The same key does the change only once. By default each call gets its own. Up to 128 printable ASCII characters. */
    idempotencyKey?: string;
}

export interface PhotoOptions extends WriteOptions {
    /** What the bytes are. */
    contentType: 'image/jpeg' | 'image/png';
}

export interface WaitOptions {
    /** How long to wait for the till, in milliseconds. Default 60000. */
    timeout?: number;
    /** Stops waiting. */
    signal?: AbortSignal;
}
