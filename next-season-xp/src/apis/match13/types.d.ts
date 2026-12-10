export type SeasonTeams = {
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