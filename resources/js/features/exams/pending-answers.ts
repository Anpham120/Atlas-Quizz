import { type PendingAnswer } from './attempt-types';

let database: Promise<IDBDatabase> | undefined;

function open(): Promise<IDBDatabase> {
    database ??= new Promise((resolve, reject) => {
        const request = indexedDB.open('atlas-quizz', 1);
        request.onupgradeneeded = () => {
            request.result.createObjectStore('pending', { keyPath: ['attempt', 'question'] });
        };
        request.onsuccess = () => resolve(request.result);
        request.onerror = () => reject(request.error);
    });
    return database;
}

export async function readPending(attempt: number): Promise<PendingAnswer[]> {
    const db = await open();
    return new Promise((resolve, reject) => {
        const range = IDBKeyRange.bound([attempt, 0], [attempt, Number.MAX_SAFE_INTEGER]);
        const request = db.transaction('pending').objectStore('pending').getAll(range);
        request.onsuccess = () => resolve(request.result as PendingAnswer[]);
        request.onerror = () => reject(request.error);
    });
}

async function change(answer: PendingAnswer, erase: boolean) {
    const db = await open();
    return new Promise<void>((resolve, reject) => {
        const transaction = db.transaction('pending', 'readwrite');
        const store = transaction.objectStore('pending');
        const key = [answer.attempt, answer.question];
        const request = store.get(key);
        request.onsuccess = () => {
            const current = request.result as PendingAnswer | undefined;
            if (erase) {
                if (current?.revision === answer.revision && current.selected_option_id === answer.selected_option_id)
                    store.delete(key);
            } else if (!current || current.revision <= answer.revision) {
                store.put(answer);
            }
        };
        transaction.oncomplete = () => resolve();
        transaction.onabort = () => reject(transaction.error);
    });
}

export function storePending(answer: PendingAnswer) {
    return change(answer, false);
}

export function deletePending(answer: PendingAnswer) {
    return change(answer, true);
}
