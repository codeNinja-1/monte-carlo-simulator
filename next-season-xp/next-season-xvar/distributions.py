import matplotlib.pyplot as plt
import numpy as np
import pandas as pd
import scipy.stats as stats
import os

# 1. Load the CSV (no sep="\t" needed for comma-separated files)
data = pd.read_csv('next-season-xp/next-season-xvar/match13-teams-2026-by-rank.csv')


# 2. Replace "xvar" with the exact column name in your CSV
col_name = "xVar"
data.loc[data[col_name] < 1e-6, col_name] = 1e-6
values = data[col_name].dropna()

# 3. Fit a log-normal distribution
s, loc, scale = stats.lognorm.fit(values)

# 4. Plot the histogram and fitted PDF
plt.hist(values, bins=50, density=True, alpha=0.6, color="g")

xmin, xmax = plt.xlim()
x = np.linspace(xmin, xmax, 100)
p = stats.lognorm.pdf(x, s, loc, scale)
plt.plot(x, p, "k", linewidth=2)

plt.title(
    f"Best Fitting Log-Normal Distribution to {col_name}: s = {s:.2f}, loc = {loc:.2f}, scale = {scale:.2f}",
    wrap=True,
)
plt.tight_layout(pad=2.0)

script_dir = os.path.dirname(os.path.abspath(__file__))
output_path = os.path.join(script_dir, "match13-teams-2026-xvar-log-normal.png")
plt.savefig(output_path)


