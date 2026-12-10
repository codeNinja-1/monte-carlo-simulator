import { DatabaseSync, StatementSync } from "node:sqlite";

export class DataCache {
    private db: DatabaseSync;
    private setStatement: StatementSync;
    private getStatement: StatementSync;
    private deleteStatement: StatementSync;
    private memoryCache: Map<string, any>;

    constructor(name: string) {
        this.db = new DatabaseSync(name.endsWith('.db') ? name : `${name}.db`);
        this.db.exec('PRAGMA journal_mode = WAL;');

        this.db.exec(`
            CREATE TABLE IF NOT EXISTS cache (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL CHECK (json_valid(value))
            ) STRICT
        `);

        this.setStatement = this.db.prepare(`
            INSERT INTO cache (key, value)
            VALUES (?, ?)
            ON CONFLICT(key) DO UPDATE SET value = excluded.value;
        `);

        this.getStatement = this.db.prepare('SELECT value FROM cache WHERE key = ?');
        this.deleteStatement = this.db.prepare('DELETE FROM cache WHERE key = ?');
        this.memoryCache = new Map();
    }
    
    async setStored(key: string, value: any) {
        this.memoryCache.set(key, value);
        this.setStatement.run(key, JSON.stringify(value));
    }

    async getStored(key: string) {
        if (this.memoryCache.has(key)) {
            return this.memoryCache.get(key);
        } else {
            const row = this.getStatement.get(key);
            const value = row ? JSON.parse(row.value as string) : undefined;
            if (value !== undefined) {
                this.memoryCache.set(key, value);
            }
            return value;
        }
    }

    async deleteStored(key: string) {
        this.memoryCache.delete(key);
        this.deleteStatement.run(key);
    }

    async hasStored(key: string) {
        if (this.memoryCache.has(key)) {
            return true;
        }
        const row = this.getStatement.get(key);
        return !!row;
    }

    async setMemory(key: string, value: any) {
        this.memoryCache.set(key, value);
    }

    async getMemory(key: string) {
        return this.memoryCache.get(key);
    }

    async deleteMemory(key: string) {
        this.memoryCache.delete(key);
    }

    async hasMemory(key: string) {
        return this.memoryCache.has(key);
    }

    async useStored<T>(key: string, compute: () => Promise<T>, refresh?: boolean): Promise<T> {
        if (!refresh) {
            const cachedValue = await this.getStored(key);
            if (cachedValue !== undefined) {
                return cachedValue;
            }
        }

        const computedValue = await compute();
        await this.setStored(key, computedValue);
        return computedValue;
    }

    async useMemory<T>(key: string, compute: () => Promise<T>, refresh?: boolean): Promise<T> {
        if (!refresh) {
            const cachedValue = this.memoryCache.get(key);
            if (cachedValue !== undefined) {
                return cachedValue;
            }
        }

        const computedValue = await compute();
        this.memoryCache.set(key, computedValue);
        return computedValue;
    }
}