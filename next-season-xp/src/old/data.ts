import { getTeamSeason, getTeamEvents, fetchTeams, loadSparseCache, saveBundledCache, loadBundledCache } from "./match13-api.ts";

await loadBundledCache();

// console.log((await getTeamSeason(6962, 2026, { offseason: false }))!);
// const eventData = await getTeamEvents(6962, 2026, { offseason: true });
// console.log((eventData!.events[0].xpPrePlayoff! + eventData!.events[0].xpEnd!) / 2);
await fetchTeams(2026, { offseason: true });
await fetchTeams(2026, { offseason: false });
await fetchTeams(2025, { offseason: true });
await fetchTeams(2025, { offseason: false });
await fetchTeams(2024, { offseason: true });
await fetchTeams(2024, { offseason: false });
await fetchTeams(2023, { offseason: true });
await fetchTeams(2023, { offseason: false });
await fetchTeams(2022, { offseason: true });
await fetchTeams(2022, { offseason: false });

await saveBundledCache();