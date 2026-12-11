import pandas as pd
import matplotlib.pyplot as plt
import random
import numpy as np
from scipy import stats


def load_year(year):
    data = pd.read_csv(
        "results/xp-distribution/xp-" + str(year) + "-season.tsv", sep="\t"
    )
    data.loc[data["XP"] < 1e-6, "XP"] = 1e-6
    return data


def fit_lognorm(xp_values):
    shape, loc, scale = stats.lognorm.fit(xp_values)
    return shape, loc, scale


def calculate_percentiles(xp_values, shape, loc, scale):
    return stats.lognorm.cdf(xp_values, shape, loc, scale)


year_2025 = load_year(2025)
year_2026 = load_year(2026)
year_2027 = load_year(2027)
year_2025 = year_2025.rename(columns={"XP": "XP_2025"})
year_2026 = year_2026.rename(columns={"XP": "XP_2026"})
data = pd.merge(year_2025, year_2026, on="Team #")

shape_2025, loc_2025, scale_2025 = fit_lognorm(data["XP_2025"])
data["Percentile_2025"] = calculate_percentiles(
    data["XP_2025"], shape_2025, loc_2025, scale_2025
)

shape_2026, loc_2026, scale_2026 = fit_lognorm(data["XP_2026"])
data["Percentile_2026"] = calculate_percentiles(
    data["XP_2026"], shape_2026, loc_2026, scale_2026
)

data["Percentile_2027"] = data["Percentile_2026"]
data["Prediction_2027"] = stats.lognorm.ppf(
    data["Percentile_2027"], shape_2025, loc_2025, scale_2025
)
data["Standard_Error_2027"] = np.sqrt(20.0 * data["Prediction_2027"])

median_xp = data["Prediction_2027"].median()
median_std_err = data["Standard_Error_2027"].median()

# Add missing entries from 2027 back with median predictions and standard errors

for team in year_2027["Team #"]:
    if team not in data["Team #"].values:
        data = pd.concat([
            data,
            pd.DataFrame({
                "Team #": [team],
                "Prediction_2027": [median_xp],
                "Standard_Error_2027": [median_std_err]
            })
        ], ignore_index=True)

# Remove teams that are not in the 2027 data
data = data[data["Team #"].isin(year_2027["Team #"].values)]

export_data = data[["Team #", "Prediction_2027", "Standard_Error_2027"]]

export_data = export_data.sort_values(by="Prediction_2027", ascending=False)

export_data.to_csv("results/xp-distribution/xp-2027-prediction.tsv", sep="\t", index=False)
