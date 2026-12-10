import pandas as pd
import matplotlib.pyplot as plt
import random
import numpy as np
from scipy import stats

def load_year(year):
    data = pd.read_csv("results/xp-distribution/xp-" + str(year) + "-season.tsv", sep="\t")
    data.loc[data["XP"] < 1e-6, "XP"] = 1e-6
    return data

def fit_lognorm(xp_values):
    shape, loc, scale = stats.lognorm.fit(xp_values)
    return shape, loc, scale

def calculate_percentiles(xp_values, shape, loc, scale):
    return stats.lognorm.cdf(xp_values, shape, loc, scale)

year_2025 = load_year(2025)
year_2026 = load_year(2026)
year_2025 = year_2025.rename(columns={"XP": "XP_2025"})
year_2026 = year_2026.rename(columns={"XP": "XP_2026"})
data = pd.merge(year_2025, year_2026, on="Team #")

# export data
data.to_csv("results/xp-distribution/merged-xp-2025-2026.tsv", sep="\t", index=False)

shape_2025, loc_2025, scale_2025 = fit_lognorm(data["XP_2025"])
data["Percentile_2025"] = calculate_percentiles(
    data["XP_2025"], shape_2025, loc_2025, scale_2025
)

shape_2026, loc_2026, scale_2026 = fit_lognorm(data["XP_2026"])

data["XP_Prediction_2026"] = stats.lognorm.ppf(data["Percentile_2025"], shape_2026, loc_2026, scale_2026)

plt.scatter(data["XP_2026"], data["XP_Prediction_2026"])
plt.plot([data["XP_2026"].min(), data["XP_2026"].max()],
         [data["XP_2026"].min(), data["XP_2026"].max()],
         'r--')
plt.xlabel("Actual XP 2026")
plt.ylabel("Predicted XP 2026")
plt.gcf().set_size_inches(10, 8)
plt.savefig("results/xp-distribution/xp-prediction-2026.png")
plt.close()

data["Residual"] = data["XP_2026"] - data["XP_Prediction_2026"]

plt.scatter(data["XP_Prediction_2026"], data["Residual"], alpha=0.7)
plt.xlabel("Predicted XP 2026")
plt.ylabel("Residual")
plt.gcf().set_size_inches(10, 8)
plt.savefig("results/xp-distribution/residuals-2026.png")
plt.close()

data["Squared Residual"] = data["Residual"] ** 2

# Fit line to squared residual
slope_2026 = np.dot(data["XP_Prediction_2026"], data["Squared Residual"]) / np.dot(data["XP_Prediction_2026"], data["XP_Prediction_2026"])
fit_2026_fn = np.poly1d([slope_2026, 0])

print(fit_2026_fn.coefficients)

plt.plot(data["XP_Prediction_2026"], data["Squared Residual"], 'o', alpha=0.7)
plt.plot(data["XP_Prediction_2026"], fit_2026_fn(data["XP_Prediction_2026"]), 'r--')
plt.xlabel("Predicted XP 2026")
plt.ylabel("Squared Residual")
plt.gcf().set_size_inches(10, 8)
plt.savefig("results/xp-distribution/squared-residuals-2026.png")
plt.close()