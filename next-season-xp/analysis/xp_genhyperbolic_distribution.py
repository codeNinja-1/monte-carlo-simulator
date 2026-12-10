import pandas as pd
import matplotlib.pyplot as plt
import numpy as np
import scipy.stats as stats

data = pd.read_csv("results/xp-distribution/xp-2026-season.tsv", sep="\t")
xp_values = data["XP"]

# Fit a normal distribution to the data
p, a, b, loc, scale = stats.genhyperbolic.fit(xp_values, fp=0.5)

# Plot the histogram and the fitted normal distribution
plt.hist(xp_values, bins=50, density=True, alpha=0.6, color="g")

xmin, xmax = plt.xlim()
x = np.linspace(xmin, xmax, 100)
pdf = stats.genhyperbolic.pdf(x, p, a, b, loc, scale)
plt.plot(x, pdf, "k", linewidth=2)
plt.title(
    f"Best Fitting Generalized Hyperbolic Distribution to XP Values (2026): p = {p:.2f}, a = {a:.2f}, b = {b:.2f}, loc = {loc:.2f}, scale = {scale:.2f}",
    wrap=True,
)
plt.tight_layout(pad=2.0)
plt.savefig("results/xp-distribution/xp-2026-season-genhyperbolic.png")
plt.close()
