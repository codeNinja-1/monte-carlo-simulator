import { RateLimit, RateLimits } from "../utils/rate-limits.ts";
import { FetchCache } from "../utils/fetch-cache.ts";
import { SeasonTeams, TeamSeason } from "./types.ts";
import { styleText } from 'node:util';
import 'dotenv/config';

let warningChecked = false;

/**
 * Gets the Match13 API key from the environment variable named MATCH13_API_KEY.
 * 
 * @returns the API key, or null if no key is available.
 */
export function getMatch13APIKey(): string | null {
    if (!warningChecked) {
        if (!process.env.MATCH13_API_KEY) {
            throw new Error("Could not find environment variable: 'MATCH13_API_KEY', which is required for accessing the Match13 API.");
        }

        warningChecked = true;
    }

    return process.env.MATCH13_API_KEY || null;
}

/**
 * The root URL for the Match13 API.
 */
const apiRoot = "https://actions.match13.com/v1/";

/**
 * The rate limits for the Match13 API.
 */
const rateLimits = new RateLimits(
    new RateLimit(0, 60, 60),
    new RateLimit(1, 1000, 3600),
    new RateLimit(2, 30000, 604800, 1000)
);

/**
 * The cache for Match13 API fetches.
 */
const cache = new FetchCache("cache/match13/fetch");

/**
 * Fetches data from the Match13 API. Caching exists to avoid unnecessary rate
 * limiting, but the caching system is slow due to file system access.
 * 
 * @param path the API endpoint path.
 * @param queryParams optional query parameters.
 * @param refresh if true, bypasses the cache and fetches fresh data.
 * @returns the API response, or null if the resource is not found (404).
 */
export async function fetchMatch13(path: string, queryParams?: { [key: string]: string }, refresh?: boolean): Promise<any> {
    // Wait until the rate limits allow for a new request.
    await rateLimits.untilReady();

    // Compute a path relative to the API root, removing any leading slash and
    // appending query parameters
    path = path.startsWith("/") ? path.slice(1) : path;

    if (queryParams && Object.entries(queryParams).length > 0) {
        const urlParams = new URLSearchParams();

        for (const [key, value] of Object.entries(queryParams)) {
            urlParams.set(key, value);
        }

        path += "?" + urlParams.toString();
    }

    // If refreshing is not forced, attempt to retrieve the response from the
    // cache first.
    if (!refresh) {
        try {
            const cached = await cache.get(path);

            if (cached !== undefined) {
                return cached;
            }
        } catch (error) {
            if ((error as NodeJS.ErrnoException)?.code !== "ENOENT") {
                throw error;
            }
        }
    }

    // Send the request to the API.
    let url = apiRoot + path;

    console.log(`${styleText('cyan', 'GET')} ${url}`);

    const response = await fetch(url, {
        headers: {
            'Authorization': 'Bearer ' + getMatch13APIKey()
        }
    });

    // Update the rate limits based on the response headers.
    rateLimits.update(response);

    // If the response is OK, parse the JSON body, cache it, and return it.
    // Otherwise, handle the error based on the status code.
    if (response.ok) {
        const body = await response.json();

        await cache.set(path, body);

        return body;
    } else if (response.status == 401) {
        throw new Error("Received an unauthorized status code when fetching from Match13. Ensure the API key is correct.\n" + JSON.stringify(await response.json(), null, 2));
    } else if (response.status == 429) {
        const body = await response.json();
        throw new Error("Rate limited:\n" + JSON.stringify(body, null, 2));
    } else if (response.status == 404) {
        return null;
    } else if (response.status == 400 || response.status == 422) {
        throw new Error("Bad request: GET " + url + "\n" + JSON.stringify(await response.json(), null, 2));
    } else if (response.status == 405) {
        throw new Error("Method not allowed: GET " + url + "\n" + JSON.stringify(await response.json(), null, 2) + "\nAllowed methods: " + response.headers.get("Allow"));
    } else if (response.status == 500) {
        throw new Error("Match13 internal server error");
    } else {
        throw new Error("Match13 returned code " + response.status + " " + response.statusText + ": GET " + url + "\n" + JSON.stringify(await response.json(), null, 2));
    }
}

/**
 * Fetches the list of teams and their statistics for a given year from the
 * Match13 API, by calling the years/[year]/teams endpoint. Automatically
 * handles pagination to fetch all teams.
 * 
 * @param year The year of the season to fetch teams for.
 * @param offseason Whether to include the offseason in statistics.
 * @param refresh Whether to force a refresh of the cached data.
 * @returns The list of teams and their statistics for the specified year.
 */
export async function fetchTeams(year: number, offseason?: boolean, refresh?: boolean): Promise<SeasonTeams> {
    let page = 1;
    let teams: TeamSeason[] = [];
    let total: number = 0;

    do {
        const response = await fetchMatch13(
            `years/${year}/teams`,
            {
                scope: offseason ? "all" : "season",
                include_copr: "true",
                limit: "1000",
                page: page.toString()
            },
            refresh
        );

        teams = teams.concat(response?.teams || []);
        total += response?.total || 0;
        page = response?.nextPage;
    } while (page);

    return { teams, total, year };
}