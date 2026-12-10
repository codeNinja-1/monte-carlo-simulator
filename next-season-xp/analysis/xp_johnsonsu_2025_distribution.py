import pandas as pd
import matplotlib.pyplot as plt
import numpy as np
import scipy.stats as stats

data = pd.read_csv("results/xp-distribution/xp-2025-season.tsv", sep="\t")
xp_values = data["XP"]

# Fit a normal distribution to the data
a, b, loc, scale = stats.johnsonsu.fit(xp_values)

# Plot the histogram and the fitted normal distribution
plt.hist(xp_values, bins=50, density=True, alpha=0.6, color='g')

xmin, xmax = plt.xlim()
x = np.linspace(xmin, xmax, 100)
p = stats.johnsonsu.pdf(x, a, b, loc, scale)
plt.plot(x, p, 'k', linewidth=2)
plt.title(
    f"Best Fitting Johnson SU Distribution to XP Values: a = {a:.2f},  b = {b:.2f}, loc = {loc:.2f}, scale = {scale:.2f}",
    wrap=True,
)
plt.tight_layout(pad=2.0)
plt.savefig("results/xp-distribution/xp-2025-season-johnsonsu.png")
plt.close()
