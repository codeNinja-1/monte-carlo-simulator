import 'dotenv/config';
import fs from 'fs/promises';
import path from 'path';

let warningChecked = false;

/**
 * Gets the Match13 API key from the environment variable named MATCH13_API_KEY.
 * 
 * @returns the API key, or null if no key is available.
 */
export function getMatch13APIKey(): string | null {
    if (!warningChecked) {
        if (!process.env.MATCH13_API_KEY) {
            console.warn("Could not find environment variable: 'MATCH13_API_KEY'. Match13 API may not work.")
        }

        warningChecked = true;
    }

    return process.env.MATCH13_API_KEY || null;
}

const apiRoot = "https://actions.match13.com/v1/";

class RateLimit {
    private index: number;
    private reset: number;
    private limit: number;
    private remaining: number;
    private period: number;
    private lowerLimit: number | undefined;

    constructor(index: number, limit: number, period: number, lowerLimit?: number) {
        this.index = index;
        this.limit = limit;
        this.remaining = limit;
        this.reset = -1;
        this.period = period;
        this.lowerLimit = lowerLimit;
    }

    untilReady(): Promise<void> {
        if (Date.now() > this.reset) {
            this.reset += this.period;
            this.remaining = this.limit;
        }

        if (this.reset == -1 || this.remaining > 0) {
            return new Promise(resolve => {
                this.remaining--;
                resolve();
            });
        } else {
            return new Promise(resolve => {
                let untilReset = this.reset - Date.now() * 1000.0;

                setTimeout(() => {
                    this.remaining--;
                    resolve();
                }, untilReset * 1000.0);
            })
        }
    }

    update(response: Response): void {
        const remainingString = response.headers.get("X-RateLimit-Remaining");

        if (remainingString !== null) {
            this.remaining = remainingString.split(",").map(value => parseInt(value.trim()))[this.index];
        }

        const resetString = response.headers.get("X-RateLimit-Reset");

        if (resetString !== null) {
            this.reset = resetString.split(",").map(value => Date.now() * 1000.0 + parseFloat(value.trim()))[this.index];
        }

        if (this.lowerLimit && this.limit - this.remaining > this.lowerLimit) {
            throw new Error("Hit lower rate limit of " + this.lowerLimit + ". " + this.remaining + " remaining calls out of " + this.limit);
        }
    }
}

class RateLimits {
    private limits: RateLimit[];

    constructor(...limits: RateLimit[]) {
        this.limits = limits;
    }

    async untilReady(): Promise<void> {
        await Promise.all(this.limits.map(l => l.untilReady()));
    }

    update(response: Response): void {
        this.limits.forEach(l => l.update(response));
    }
}

const rateLimits = new RateLimits(
    new RateLimit(0, 60, 60),
    new RateLimit(1, 1000, 3600),
    new RateLimit(2, 30000, 604800, 100)
);

const inMemoryCache = new Map<string, any>();

const notCached = Symbol('notCached');

export async function loadSparseCache(): Promise<void> {
    const cacheDir = "cache/match13";
    try {
        const files = await fs.readdir(cacheDir, { withFileTypes: true, recursive: true });
        for (const file of files) {
            if (file.isFile()) {
                const filePath = path.join(file.parentPath, file.name);
                const cached = JSON.parse(await fs.readFile(filePath, "utf-8"));
                const relativePath = path.relative(cacheDir, filePath);
                inMemoryCache.set(relativePath, cached);
            }
        }
    } catch (e) {
        // Directory doesn't exist or can't be read, ignore
    }

    console.log("Loaded sparse cache");
}

export async function loadBundledCache(): Promise<void> {
    const bundledFile = "cache/match13/bundled.json";
    try {
        const cached = JSON.parse(await fs.readFile(bundledFile, "utf-8"));
        for (const [key, value] of Object.entries(cached)) {
            inMemoryCache.set(key, value);
        }
    } catch (e) {
        // File doesn't exist or can't be read, ignore
    }

    console.log("Loaded bundled cache");
}

export async function saveBundledCache(): Promise<void> {
    console.log("Saving bundled cache");

    const bundledFile = "cache/match13/bundled.json";
    const bundledData: { [key: string]: any } = {};
    for (const [key, value] of inMemoryCache.entries()) {
        bundledData[key] = value;
    }
    await fs.mkdir(path.dirname(bundledFile), { recursive: true });
    await fs.writeFile(bundledFile, JSON.stringify(bundledData), "utf-8");
}

export async function getCache(path: string): Promise<any> {
    if (inMemoryCache.has(path)) {
        return inMemoryCache.get(path);
    }

    try {
        console.log(`READ cache/match13/${path}`)
        const cached = JSON.parse(await fs.readFile("cache/match13/" + path, "utf-8"));
        inMemoryCache.set(path, cached);
        return cached;
    } catch (e) {
        return notCached;
    }
}

export async function setCache(path: string, data: any): Promise<void> {
    if (inMemoryCache.has(path) && JSON.stringify(inMemoryCache.get(path)) === JSON.stringify(data)) {
        return;
    }

    console.log("Cache write for " + path);

    inMemoryCache.set(path, data);
    const file = "cache/match13/" + path;
    await fs.mkdir(file.substring(0, file.lastIndexOf("/")), { recursive: true });
    await fs.writeFile(file, JSON.stringify(data), "utf-8");
}

export async function cache(path: string, fetcher: () => Promise<any>, refresh?: boolean): Promise<any> {
    if (!refresh) {
        const cached = await getCache(path);
        if (cached !== notCached) {
            return cached;
        }
    }

    const data = await fetcher();
    await setCache(path, data);
    return data;
}

export async function fetchMatch13(path: string, params?: { [key: string]: string }, refresh?: boolean): Promise<any> {
    await rateLimits.untilReady();

    path = path.startsWith("/") ? path.slice(1) : path;

    if (params && Object.entries(params).length > 0) {
        const urlParams = new URLSearchParams();

        for (const [key, value] of Object.entries(params)) {
            urlParams.set(key, value);
        }

        path += "?" + urlParams.toString();
    }

    let url = apiRoot + path;

    if (!refresh) {
        try {
            const cached = await getCache("url/" + path);

            if (cached !== notCached) {
                return cached;
            }
        } catch (e) {
            // File doesn't exist or can't be read, continue to fetch from API
        }
    }

    console.log(`GET ${url}`);

    const apiKey = getMatch13APIKey();

    if (apiKey == null) {
        throwAndLog("Missing Match13 API key. To add an API key, set the environment variable: 'MATCH13_API_KEY'.");
    }

    const response = await fetch(url, {
        headers: {
            'Authorization': 'Bearer ' + apiKey
        }
    });

    rateLimits.update(response);

    if (response.ok) {
        const body = await response.json();

        await setCache("url/" + path, body);

        return body;
    } else if (response.status == 401) {
        throwAndLog("Received an unauthorized status code when fetching from Match13. Ensure the API key is correct.\n" + JSON.stringify(await response.json(), null, 2));
    } else if (response.status == 429) {
        const body = await response.json();
        console.error("Rate limited:\n" + JSON.stringify(body, null, 2));
        await new Promise(resolve => setTimeout(resolve, (body.retryAfter + 1) * 1000));
        throw new Error("Rate limited:\n" + JSON.stringify(body, null, 2));
    } else if (response.status == 404) {
        return null;
    } else if (response.status == 400 || response.status == 422) {
        throwAndLog("Bad request: GET " + url + "\n" + JSON.stringify(await response.json(), null, 2));
    } else if (response.status == 405) {
        throwAndLog("Method not allowed: GET " + url + "\n" + JSON.stringify(await response.json(), null, 2) + "\nAllowed methods: " + response.headers.get("Allow"));
    } else if (response.status == 500) {
        throwAndLog("Match13 internal server error");
    } else {
        throwAndLog("Match13 returned code " + response.status + " " + response.statusText + ": GET " + url + "\n" + JSON.stringify(await response.json(), null, 2));
    }
}

function throwAndLog(error: string) {
    console.error(error);
    throw error;
}

/**
 * Represents the statistics of a team in a particular season.
 */
export type TeamSeason = {
    /**
     * The components of the team's xP
     */
    components: { [key: string]: number },
    /**
     * The team's DPR (defensive power rating)
     */
    dpr: number,
    /**
     * The team's Elo rating
     */
    elo: number,
    /**
     * The team's EPA (expected points added)
     */
    epa: number,
    /**
     * The team's normalized xP
     */
    normXp: number,
    /**
     * The team's OPR (offensive power rating)
     */
    opr: number,
    /**
     * The team's percentile ranking
     */
    percentile: number,
    /**
     * The team's rank
     */
    rank: number,
    /**
     * The team number
     */
    teamNumber: number,
    /**
     * The team's autonomous xP
     */
    xAuto: number,
    /**
     * The team's first ranking point xP
     */
    xRp1: number | null,
    /**
     * The team's second ranking point xP
     */
    xRp2: number | null,
    /**
     * The team's third ranking point xP
     */
    xRp3: number | null,
    /**
     * The team's teleoperated xP
     */
    xTele: number,
    /**
     * The team's xP variance
     */
    xVar: number,
    /**
     * The team's total xP
     */
    xp: number,
    /**
     * The team's xpFast
     */
    xpFast: number,
    /**
     * The team's xpSlow
     */
    xpSlow: number,
    /**
     * The year of the season
     */
    year: number,
    /**
     * The components of the team's OPR (offensive power rating)
     */
    copr?: {
        [key: string]: number | null
    }
}

/**
 * Fetches the statistics of a team in a particular season and year, using the
 * url-level cache.
 * 
 * @param team The team number to get the statistics of
 * @param year The year
 * @param options Optional parameters for the request
 * @param options.offseason Whether to get the offseason statistics
 * @param options.oprComponents Whether to include OPR components in the response
 * @returns A promise resolving in the team's statistics for the season
 */
export async function fetchTeamSeason(
    team: string | number,
    year: string | number,
    options?: { offseason?: boolean, oprComponents?: boolean, refresh?: boolean }
): Promise<TeamSeason | null> {
    const params: { scope?: "season" | "all", include_copr?: "true" } = {};

    if (options?.offseason) {
        params.scope = "all";
    }

    if (options?.oprComponents) {
        params.include_copr = "true";
    }

    return await fetchMatch13(`teams/${team}/years/${year}`, params, options?.refresh);
}

/**
 * Gets the statistics of a team in a particular season and year, using the
 * data-level and url-level cache.
 * 
 * @param team The team number to get the statistics of
 * @param year The year
 * @param options Optional parameters for the request
 * @param options.offseason Whether to get the offseason statistics
 * @param options.oprComponents Whether to include OPR components in the response
 * @returns A promise resolving in the team's statistics for the season
 */
export async function getTeamSeason(
    team: string | number,
    year: string | number,
    options?: { offseason?: boolean, refresh?: boolean }
): Promise<TeamSeason | null> {
    return await cache(
        "teams/" + team + "/" + year + "/stats" + (options?.offseason ? "_all" : "_season") + ".json",
        () => fetchTeamSeason(team, year, { offseason: options?.offseason, oprComponents: true, refresh: options?.refresh }),
        options?.refresh
    );
}

/**
 * Represents an event that a team participates in during a season.
 */
export type TeamEvent = {
    /**
     * The components of the team's OPR (offensive power rating) for the event
     */
    components: { [key: string]: number | null },
    /**
     * The team's district points for the event
     */
    districtPoints: number | null,
    /**
     * The team's DPR (defensive power rating) for the event
     */ 
    dpr: number,
    /**
     * The team's ELO for the event
     */
    elo: number,
    /**
     * The team's EPA (expected points added) for the event
     */
    epa: number,
    /**
     * The event key of the event
     */
    eventKey: string,
    /**
     * The team's OPR (offensive power rating) for the event
     */
    opr: number,
    /**
     * The team's regional points for the event
     */
    regionalPoints: number | null,
    /**
     * The team's SOS (strength of schedule) for the event
     */
    sos: number | null,
    /**
     * The team's xAuto for the event
     */
    xAuto: number | null,
    /**
     * The team's xEnd for the event
     */
    xEnd: number | null,
    /**
     * The team's xRp1 for the event
     */
    xRp1: number | null,
    /**
     * The team's xRp2 for the event
     */
    xRp2: number | null,
    /**
     * The team's xRp3 for the event
     */
    xRp3: number | null,
    /**
     * The team's xTele for the event
     */
    xTele: number | null,
    /**
     * The team's xVar for the event
     */
    xVar: number | null,
    /**
     * The team's xpEnd for the event
     */
    xpEnd: number | null,
    /**
     * The team's xpFast for the event
     */
    xpFast: number | null,
    /**
     * The team's xpMax for the event
     */
    xpMax: number | null,
    /**
     * The team's xpMean for the event
     */
    xpMean: number | null,
    /**
     * The team's xpPrePlayoff for the event
     */
    xpPrePlayoff: number | null,
    /**
     * The team's xpSlow for the event
     */
    xpSlow: number | null,
    /**
     * The team's xpStart for the event
     */
    xpStart: number | null
};

/**
 * Represents the events of a team in a particular season and year.
 */
export type TeamEvents = {
    /**
     * The events of the team in the season
     */
    events: TeamEvent[],
    /**
     * The team number
     */
    teamNumber: number,
    /**
     * The year of the season
     */
    year: number
};

/**
 * Gets the events of a team in a particular season and year, using the
 * url-level cache.
 * 
 * @param team The team number to get the events of
 * @param year The year
 * @param options Optional parameters for the request
 * @param options.offseason Whether to get the offseason statistics
 * @param options.oprComponents Whether to include OPR components in the response
 * @returns A promise resolving in the team's events for the season
 */
export async function fetchTeamEvents(
    team: string | number,
    year: string | number,
    options?: { offseason?: boolean, oprComponents?: boolean, refresh?: boolean }
): Promise<TeamEvents | null> {
    const params: { scope?: "season" | "all", include_copr?: "true" } = {};

    if (options?.offseason) {
        params.scope = "all";
    }

    if (options?.oprComponents) {
        params.include_copr = "true";
    }

    return await fetchMatch13(`teams/${team}/years/${year}/events`, params, options?.refresh);
}

/**
 * Gets the events of a team in a particular season and year, using the
 * url-level and data-level cache.
 * 
 * @param team The team number to get the events of
 * @param year The year
 * @param options Optional parameters for the request
 * @param options.offseason Whether to get the offseason statistics
 * @param options.refresh Whether to refresh the cache
 * @returns A promise resolving in the team's events for the season
 */
export async function getTeamEvents(
    team: string | number,
    year: string | number,
    options?: { offseason?: boolean, refresh?: boolean }
): Promise<TeamEvents | null> {
    return await cache(
        "teams/" + team + "/" + year + "/events" + (options?.offseason ? "_all" : "_season") + ".json",
        () => fetchTeamEvents(team, year, { offseason: options?.offseason, oprComponents: true, refresh: options?.refresh })
    )
}

export type Teams = {
    /**
     * The list of teams for the season
     */
    teams: TeamSeason[],
    /**
     * The total number of teams for the season
     */
    total: number,
    /**
     * The year of the season
     */
    year: number
}

export async function fetchTeams(year: number, options?: { offseason?: boolean, oprComponents?: boolean, refresh?: boolean }) {
    let page = 1;
    let nextPage;
    let teams: TeamSeason[] = [];
    let total;
    let reponseYear;

    do {
        const params: Record<string, string> = {};

        if (options?.oprComponents) {
            params.include_copr = "true";
        }

        if (options?.offseason) {
            params.scope = "all";
        }

        params.limit = "1000";
        params.page = page.toString();

        const response = await fetchMatch13(`years/${year}/teams`, params, options?.refresh);
        teams = teams.concat(response?.teams || []);
        total = response?.total;
        reponseYear = response?.year;
        nextPage = response?.nextPage;
        page++;
    } while (nextPage);

    await Promise.all(teams.map(team =>
        setCache(
            "teams/" + team.teamNumber + "/" + year + "/stats" + (options?.offseason ? "_all" : "_season") + ".json",
            team
        )
    ));

    return {
        teams,
        total,
        year: reponseYear
    };
}