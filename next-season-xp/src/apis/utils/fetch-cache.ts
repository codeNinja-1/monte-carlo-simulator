import fs from "fs/promises";
import { dirname } from "path";

/**
 * A simple file system cache.
 */
export class FetchCache {
    private path: string;
    private entries: Map<string, any>;

    constructor(path: string) {
        this.path = path;
        this.entries = new Map();
    }

    /**
     * Loads the cached data for the given URL from the file system, if it exists.
     * If the data is already in memory, this is a no-op.
     */
    async load(url: string): Promise<void> {
        if (this.entries.has(url)) {
            return;
        }

        const path = `${this.path}/${urlToPath(url)}`;
        try {
            const data = await fs.readFile(path, 'utf-8');
            const parsed = JSON.parse(data);
            this.entries.set(url, parsed);
        } catch (err) {
            if ((err as NodeJS.ErrnoException).code === 'ENOENT') {
                return;
            }
            throw err;
        }
    }

    /**
     * Caches the given data for the specified URL both in memory and on the
     * file system. If the data is already cached in memory, this is a no-op.
     * Throws an error if the data is undefined.
     */
    async set(url: string, data: any): Promise<void> {
        if (data === undefined) {
            throw new Error("Cannot cache undefined data. Use null instead.");
        }

        if (this.entries.has(url)) {
            return;
        }

        this.entries.set(url, data);

        const path = `${this.path}/${urlToPath(url)}`;
        await fs.mkdir(dirname(path), { recursive: true });
        await fs.writeFile(path, JSON.stringify(data));
    }

    /**
     * Checks if the cache has data for the given URL. Loads the data from the
     * file system if it is not already in memory.
     */
    async has(url: string): Promise<boolean> {
        await this.load(url);

        return this.entries.has(url);
    }

    /**
     * Retrieves the cached data for the given URL. Loads the data from the
     * file system if it is not already in memory.
     */
    async get(url: string): Promise<any> {
        await this.load(url);

        return this.entries.get(url);
    }

    /**
     * Clears the cached data for the given URL both in memory and on the file
     * system.
     */
    async clear(url: string): Promise<void> {
        this.entries.delete(url);
        const path = `${this.path}/${urlToPath(url)}`;
        try {
            await fs.unlink(path);
        } catch (err) {
            if ((err as NodeJS.ErrnoException).code === 'ENOENT') {
                return;
            }
            throw err;
        }
    }
}

function urlToPath(url: string): string {
  return encodeURIComponent(url)
    .replace(/\*/g, '%2A')
    .replace(/\.$/, '%2E') + ".json";
}