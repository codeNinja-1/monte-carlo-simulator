import pandas as pd
import numpy as np
from scipy import stats
from pathlib import Path
import matplotlib.pyplot as plt

# Find all years for which XP distribution files exist
years = []

for item in Path("results/xp-distribution").iterdir():
    stem_split = item.stem.split("-")

    if item.is_file() and item.suffix == ".tsv" and len(stem_split) == 3 and stem_split[0] == "xp" and stem_split[1].isdigit() and stem_split[2] == "season":
        year = int(stem_split[1])
        years.append(year)

# Sort the years in ascending order
years.sort()

# Collect dataframes of season data for each year
season_data = {}
for year in years:
    file_path = Path(f"results/xp-distribution/xp-{year}-season.tsv")
    if file_path.exists():
        df = pd.read_csv(file_path, sep="\t")
        df.loc[df["XP"] < 1, "XP"] = 1
        season_data[year] = df

# Add log normal distribution log-space standard deviation and mean for each year's XP values
for year, df in season_data.items():
    log_xp = np.log(df["XP"])
    season_data[year]["Log Mean"] = log_xp.mean()
    season_data[year]["Log Std"] = log_xp.std(ddof=0)

# Calculate z-scores for each year's XP values
for year, df in season_data.items():
    df["Z"] = stats.gzscore(df["XP"])

# Predict future XP values
prediction_weights = [ 0.6, 0.3, 0.1 ]

print(prediction_weights)

# total_rmse = 0
year_count = 0

for i in range(len(years)):
    # Make sure there is enough historical data to make a prediction
    has_enough_data = True
    for j in range(0, len(prediction_weights)):
        if not ((years[i] - j - 1) in season_data):
            has_enough_data = False
            break
    if not has_enough_data:
        continue

    # Combine the dataframes
    combined_df = season_data[years[i]].copy()
    for j in range(0, len(prediction_weights)):
        year_to_use = years[i] - j - 1
        df_to_add = season_data[year_to_use][["Team #", "Z"]].copy()
        df_to_add = df_to_add.rename(columns={"Z": f"Z-{j}"})
        if combined_df.empty:
            combined_df = df_to_add
        else:
            combined_df = combined_df.merge(df_to_add, on="Team #", how="inner")

    predicted_z = 0
    for j in range(0, len(prediction_weights)):
        predicted_z += combined_df[f"Z-{j}"] * prediction_weights[j]
    combined_df["Predicted Z"] = predicted_z
    combined_df["Delta Z"] = combined_df["Predicted Z"] - combined_df["Z"]

    standard_deviation = combined_df["Delta Z"].std(ddof=0)
    rmse = np.sqrt((combined_df["Delta Z"] ** 2).mean())

    print(f"Year: {years[i]}, Standard Deviation: {standard_deviation}, Root Mean Squared Error: {rmse}")

    std_dev_z_space = rmse
    print(f"Standard Deviation in Z-Space: {std_dev_z_space}")

    log_mean = season_data[years[i]]["Log Mean"][0]
    log_std = season_data[years[i]]["Log Std"][0]

    log_xp_dist_mean = log_mean + combined_df["Predicted Z"] * log_std
    log_xp_dist_std = log_std * std_dev_z_space

    combined_df["Predicted XP"] = np.exp(log_xp_dist_mean + log_xp_dist_std**2 / 2)
    combined_df["Predicted XP Std"] = np.exp(log_xp_dist_mean + log_xp_dist_std**2/2) * np.sqrt(np.expm1(log_xp_dist_std**2))

    print(combined_df)

    year_count += 1

teams_2027 = pd.read_csv("results/xp-distribution/xp-2027-season-match13-predictions.tsv", sep="\t")
predictions_2027 = teams_2027[["Team #"]].copy()

for j in range(0, len(prediction_weights)):
    year_to_use = 2027 - j - 1
    if year_to_use in season_data:
        df_to_add = season_data[year_to_use][["Team #", "Z"]].copy()
        df_to_add = df_to_add.rename(columns={"Z": f"Z-{j}"})
        if predictions_2027.empty:
            predictions_2027 = df_to_add
        else:
            predictions_2027 = predictions_2027.merge(df_to_add, on="Team #", how="inner")

predicted_z_2027 = 0
for j in range(0, len(prediction_weights)):
    predicted_z_2027 += predictions_2027[f"Z-{j}"] * prediction_weights[j]
predictions_2027["Predicted Z"] = predicted_z_2027

# Assume 2025 distribution
log_mean_2027 = season_data[2025]["Log Mean"][0]
log_std_2027 = season_data[2025]["Log Std"][0]

log_xp_dist_mean_2027 = log_mean_2027 + predictions_2027["Predicted Z"] * log_std_2027
log_xp_dist_std_2027 = log_std_2027 * std_dev_z_space

predictions_2027["Predicted XP"] = np.exp(log_xp_dist_mean_2027 + log_xp_dist_std_2027**2 / 2)
predictions_2027["Predicted XP Std"] = np.exp(log_xp_dist_mean_2027 + log_xp_dist_std_2027**2/2) * np.sqrt(np.expm1(log_xp_dist_std_2027**2))

predictions_2027 = predictions_2027[["Team #", "Predicted XP", "Predicted XP Std"]].copy().sort_values("Predicted XP", ascending=False)

predictions_2027.to_csv("results/xp-distribution/xp-2027-season-predictions.tsv", sep="\t", index=False)