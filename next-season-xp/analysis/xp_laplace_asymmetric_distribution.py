import pandas as pd
import matplotlib.pyplot as plt
import numpy as np
import scipy.stats as stats

data = pd.read_csv("results/xp-distribution/xp-2026-season.tsv", sep="\t")
data.loc[data["XP"] <= 1e-6, "XP"] = 1e-6
xp_values = data["XP"]

# Fit a normal distribution to the data
kappa, loc, scale = stats.laplace_asymmetric.fit(xp_values)

# Plot the histogram and the fitted normal distribution
plt.hist(xp_values, bins=50, density=True, alpha=0.6, color="g")

xmin, xmax = plt.xlim()
x = np.linspace(xmin, xmax, 100)
p = stats.laplace_asymmetric.pdf(x, kappa, loc, scale)
plt.plot(x, p, "k", linewidth=2)
plt.title(
    f"Best Fitting Asymmetric Laplace Distribution to XP Values: kappa = {kappa:.2f}, loc = {loc:.2f}, scale = {scale:.2f}",
    wrap=True,
)
plt.tight_layout(pad=2.0)
plt.savefig("results/xp-distribution/xp-2026-season-laplace-asymmetric.png")
plt.close()
