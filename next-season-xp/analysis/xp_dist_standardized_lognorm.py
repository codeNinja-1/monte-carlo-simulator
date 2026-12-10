import pandas as pd
import matplotlib.pyplot as plt
import numpy as np
from scipy import stats

def fit_lognorm_mean_std(target_mean, target_std):
    cv2 = (target_std / target_mean) ** 2
    shape = np.sqrt(np.log1p(cv2))
    scale = target_mean / np.sqrt(1.0 + cv2)
    return stats.lognorm(shape, loc=0, scale=scale)

norm_dist = fit_lognorm_mean_std(1500, 250)

def load_with_norm_xp(season):
    data = pd.read_csv("results/xp-distribution/xp-" + season + "-season.tsv", sep="\t")
    data.loc[data["XP"] < 1e-6, "XP"] = 1e-6

    xp_values = data["XP"]
    shape, loc, scale = stats.lognorm.fit(xp_values)

    data["Percentile"] = stats.lognorm.cdf(data["XP"], shape, loc, scale)
    data["Norm_XP"] = norm_dist.ppf(data["Percentile"])
    return data


data_2025 = pd.read_csv("results/xp-distribution/xp-2025-season.tsv", sep="\t")
data_2025.loc[data_2025["XP"] < 1e-6, "XP"] = 1e-6
xp_values_2025 = data_2025["XP"]

# Fit a normal distribution to the 2025 data
shape5, loc5, scale5 = stats.lognorm.fit(xp_values_2025)

data_2026 = pd.read_csv("results/xp-distribution/xp-2026-season.tsv", sep="\t")
data_2026.loc[data_2026["XP"] < 1e-6, "XP"] = 1e-6
xp_values_2026 = data_2026["XP"]

# Fit a normal distribution to the 2026 data
shape6, loc6, scale6 = stats.lognorm.fit(xp_values_2026)

# Graph with same loc and scale
pdf_2026 = stats.lognorm.pdf(xp_values_2026, shape6, loc6, scale6)
pdf_2025 = fit_lognorm_mean_std(
    target_mean=stats.lognorm.mean(shape5, loc=loc5, scale=scale5),
    target_std=np.sqrt(stats.lognorm.var(shape5, loc=loc5, scale=scale5)),
).pdf(xp_values_2025)
pdf_2025_scaled = fit_lognorm_mean_std(
    target_mean=stats.lognorm.mean(shape6, loc=loc6, scale=scale6),
    target_std=stats.lognorm.std(shape6, loc=loc6, scale=scale6)
    / stats.lognorm.mean(shape6, loc=loc6, scale=scale6)
    * stats.lognorm.mean(shape5, loc=loc5, scale=scale5),
).pdf(xp_values_2025)

x = np.linspace(xp_values_2026.min(), xp_values_2026.max(), 100)

print("CV 2025:", stats.lognorm.std(shape5, loc=loc5, scale=scale5) / stats.lognorm.mean(shape5, loc=loc5, scale=scale5))
print("CV 2026:", stats.lognorm.std(shape6, loc=loc6, scale=scale6) / stats.lognorm.mean(shape6, loc=loc6, scale=scale6))

plt.plot(xp_values_2025, pdf_2025, "g", alpha=0.6, label="2025")
plt.plot(xp_values_2026, pdf_2026, "b", alpha=0.6, label="2026")
plt.plot(xp_values_2025, pdf_2025_scaled, "r", alpha=0.6, label="2025 Scaled")
plt.title("Lognormal Distribution with Same loc and scale")
plt.legend()
plt.tight_layout(pad=2.0)
plt.savefig("results/xp-distribution/xp-standardized-lognorm.png")
plt.close()
