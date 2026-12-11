import glob
import os
import numpy as np
import pandas as pd
from scipy import stats

# Map each year to its exact file path (or use a glob pattern if match numbers differ)
FILE_PATHS = {
    2025: "next-season-xp/next-season-xvar/match13-teams-2025-by-rank.csv",
    2026: "next-season-xp/next-season-xvar/match13-teams-2026-by-rank.csv",
}

# Possible column header variations across seasons
TEAM_COL_CANDIDATES = ["Team #", "Team", "team_number", "Team Number"]
XVAR_COL_CANDIDATES = ["xVar", "xvar", "x_var", "XVar"]


def resolve_column(df, candidates, label):
    for col in candidates:
        if col in df.columns:
            return col
    raise KeyError(
        f"Could not find {label} column. Available columns: {list(df.columns)}"
    )


def load_year(year):
    path = FILE_PATHS.get(year)
    if not path or not os.path.exists(path):
        matches = glob.glob(f"next-season-xp/next-season-xvar/*{year}*.csv")
        if not matches:
            raise FileNotFoundError(f"No CSV found for {year}.")
        path = matches[0]

    df = pd.read_csv(path)
    team_col = resolve_column(df, TEAM_COL_CANDIDATES, "Team")
    xvar_col = resolve_column(df, XVAR_COL_CANDIDATES, "xVar")

    out = df[[team_col, xvar_col]].copy()
    out.columns = ["Team #", f"xVar_{year}"]

    out["Team #"] = (
        out["Team #"].astype(str).str.replace("frc", "", case=False).str.strip()
    )
    out[f"xVar_{year}"] = pd.to_numeric(out[f"xVar_{year}"], errors="coerce")
    out = out.dropna()

    out.loc[out[f"xVar_{year}"] < 1e-6, f"xVar_{year}"] = 1e-6
    return out


# 1. Load full datasets independently
df_2025 = load_year(2025)
df_2026 = load_year(2026)

# 2. Fit 2-parameter log-normal distributions (floc=0)
shape_2025, loc_2025, scale_2025 = stats.lognorm.fit(df_2025["xVar_2025"], floc=0)
shape_2026, loc_2026, scale_2026 = stats.lognorm.fit(df_2026["xVar_2026"], floc=0)

# Convert values to standard normal Z-scores
df_2025["Z_2025"] = stats.norm.ppf(
    np.clip(
        stats.lognorm.cdf(df_2025["xVar_2025"], shape_2025, loc_2025, scale_2025),
        1e-6,
        1 - 1e-6,
    )
)
df_2026["Z_2026"] = stats.norm.ppf(
    np.clip(
        stats.lognorm.cdf(df_2026["xVar_2026"], shape_2026, loc_2026, scale_2026),
        1e-6,
        1 - 1e-6,
    )
)

# 3. Merge overlapping teams to estimate year-over-year correlation & empirical error
overlap = pd.merge(df_2025, df_2026, on="Team #")

slope, intercept, r_value, p_value, std_err = stats.linregress(
    overlap["Z_2025"], overlap["Z_2026"]
)
z_residuals = overlap["Z_2026"] - (intercept + slope * overlap["Z_2025"])
sigma_z = np.std(z_residuals, ddof=2)

# 4. Project ALL 2026 teams into 2027 (in 2025 xVar units)
z_pred_2027 = intercept + slope * df_2026["Z_2026"]

pred_cdf = stats.norm.cdf(z_pred_2027)
upper_cdf = stats.norm.cdf(z_pred_2027 + sigma_z)
lower_cdf = stats.norm.cdf(z_pred_2027 - sigma_z)

df_2026["Prediction_2027"] = stats.lognorm.ppf(
    pred_cdf, shape_2025, loc_2025, scale_2025
)
upper_xvar = stats.lognorm.ppf(upper_cdf, shape_2025, loc_2025, scale_2025)
lower_xvar = stats.lognorm.ppf(lower_cdf, shape_2025, loc_2025, scale_2025)

df_2026["Standard_Error_2027"] = (upper_xvar - lower_xvar) / 2.0

# 5. Export only Team #, Prediction_2027, and Standard_Error_2027
export_data = df_2026[["Team #", "Prediction_2027", "Standard_Error_2027"]].sort_values(
    by="Prediction_2027", ascending=False
)

output_path = "next-season-xp/next-season-xvar/xvar-prediction-2027.csv"
os.makedirs(os.path.dirname(output_path), exist_ok=True)
export_data.to_csv(output_path, index=False)
print("Saved predictions to:", os.path.abspath(output_path))