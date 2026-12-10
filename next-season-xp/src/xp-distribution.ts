import { getTeams } from "./apis/match13/index.ts";
import fs from "fs/promises";

const year = 2025;
const offseason = false;
const teams = await getTeams(year, offseason);

let output = "Team #\tXP\n";
for (const team of teams) {
    output += `${team.teamNumber}\t${team.xp}\n`;
}

await fs.mkdir("results", { recursive: true });
await fs.writeFile(`results/xp-distribution/xp-${year}-${offseason ? "all" : "season"}.tsv`, output);