import pandas as pd
import matplotlib.pyplot as plt
import numpy as np
import scipy.stats as stats

data_2025 = pd.read_csv("results/xp-distribution/xp-2025-season.tsv", sep="\t")
xp_values_2025 = data_2025["XP"]

# Fit a normal distribution to the data
a5, b5, loc5, scale5 = stats.johnsonsu.fit(xp_values_2025)

data_2026 = pd.read_csv("results/xp-distribution/xp-2026-season.tsv", sep="\t")
xp_values_2026 = data_2026["XP"]

# Fit a normal distribution to the data
a6, b6, loc6, scale6 = stats.johnsonsu.fit(xp_values_2026)

# Graph with same loc and scale
pdf_2025 = stats.johnsonsu.pdf(xp_values_2026, a5, b5, loc6, scale6)
pdf_2026 = stats.johnsonsu.pdf(xp_values_2026, a6, b6, loc6, scale6)

x = np.linspace(xp_values_2026.min(), xp_values_2026.max(), 100)

plt.plot(xp_values_2026, pdf_2025, "g", alpha=0.6, label="2025")
plt.plot(xp_values_2026, pdf_2026, "b", alpha=0.6, label="2026")
plt.title("Johnson SU Distribution with Same loc and scale")
plt.legend()
plt.tight_layout(pad=2.0)
plt.savefig("results/xp-distribution/xp-standardized-johnsonsu.png")
plt.close()
