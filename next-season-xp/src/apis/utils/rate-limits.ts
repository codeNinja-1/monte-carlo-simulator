export class RateLimit {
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

export class RateLimits {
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