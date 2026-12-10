import { DataCache } from "../utils/data-cache.ts";
import { TeamSeason } from "./types.ts";

export const cache = new DataCache("cache/match13/data");

export async function getTeams(year: number, offseason?: boolean, options?: { refreshTeams?: boolean, refreshFetch?: boolean }): Promise<TeamSeason[]> {
    return await cache.useStored(`teams/${year}/${offseason ? "all" : "season"}`, async () => {
        const { fetchTeams } = await import("./fetch.ts");
        const seasonTeams = await fetchTeams(year, offseason ?? false, options?.refreshFetch);

        return seasonTeams.teams;
    }, options?.refreshTeams);
}

async function getTeamSeasonMap(year: number, offseason?: boolean, options?: { refreshTeams?: boolean, refreshFetch?: boolean }): Promise<Map<number, TeamSeason>> {
    return await cache.useMemory(`teamSeasonMap/${year}/${offseason ? "all" : "season"}`, async () => {
        const teamSeasons = await getTeams(year, offseason, options);
        const map = new Map<number, TeamSeason>();
        for (const teamSeason of teamSeasons) {
            map.set(teamSeason.teamNumber, teamSeason);
        }
        return map;
    }, options?.refreshTeams);
}

export async function getTeam(year: number, teamNumber: number, offseason?: boolean, options?: { refreshTeams?: boolean, refreshFetch?: boolean }): Promise<TeamSeason | undefined> {
    return await cache.useStored(`teamSeason/${year}/${offseason ? "all" : "season"}/${teamNumber}`, async () => {
        const teamSeasonMap = await getTeamSeasonMap(year, offseason, options);
        return teamSeasonMap.get(teamNumber);
    }, options?.refreshTeams);
}