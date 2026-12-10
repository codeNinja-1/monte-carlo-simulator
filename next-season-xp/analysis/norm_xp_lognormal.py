import pandas as pd
import matplotlib.pyplot as plt
import random
import numpy as np
from scipy import stats

def fit_lognorm_mean_std(target_mean, target_std):
    cv2 = (target_std / target_mean) ** 2
    shape = np.sqrt(np.log1p(cv2))
    scale = target_mean / np.sqrt(1.0 + cv2)
    return stats.lognorm(shape, loc=0, scale=scale)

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
dist_2025 = stats.lognorm(shape5, loc=loc5, scale=scale5)

percentiles_2025 = stats.lognorm.cdf(xp_values_2025, shape5, loc5, scale5)

data_2026 = pd.read_csv("results/xp-distribution/xp-2026-season.tsv", sep="\t")
data_2026.loc[data_2026["XP"] < 1e-6, "XP"] = 1e-6
xp_values_2026 = data_2026["XP"]

# Fit a normal distribution to the 2026 data
shape6, loc6, scale6 = stats.lognorm.fit(xp_values_2026)
dist_2026 = stats.lognorm(shape6, loc=loc6, scale=scale6)

percentiles_2026 = stats.lognorm.cdf(xp_values_2026, shape6, loc6, scale6)

# Test distribution for normalized XP
norm_dist = fit_lognorm_mean_std(1500, 500)

def calculate_error_rate(test_xps: np.ndarray, actual_xps: np.ndarray, total_tests=10000):
    mismatches = 0
    total_tests = 10000

    for i in range(0, total_tests):
        a1i1 = random.randint(0, len(test_xps) - 1)
        a1i2 = random.randint(0, len(test_xps) - 1)
        a2i1 = random.randint(0, len(test_xps) - 1)
        a2i2 = random.randint(0, len(test_xps) - 1)

        a1t1 = test_xps[a1i1]
        a1t2 = test_xps[a1i2]
        a2t1 = test_xps[a2i1]
        a2t2 = test_xps[a2i2]

        a1x1 = actual_xps[a1i1]
        a1x2 = actual_xps[a1i2]
        a2x1 = actual_xps[a2i1]
        a2x2 = actual_xps[a2i2]

        norm_diff = (norm_dist.ppf(a1t1) + norm_dist.ppf(a1t2)) - (norm_dist.ppf(a2t1) + norm_dist.ppf(a2t2))
        xp_diff = (a1x1 + a1x2) - (a2x1 + a2x2)

        if norm_diff * xp_diff < 0:
            mismatches += 1

    return mismatches / total_tests

mismatches = 0
total_tests = 10000

for i in range(0, total_tests):
    a1p1 = random.random()
    a1p2 = random.random()
    a2p1 = random.random()
    a2p2 = random.random()

    a1_norm_xp1 = norm_dist.ppf(a1p1)
    a1_norm_xp2 = norm_dist.ppf(a1p2)
    a2_norm_xp1 = norm_dist.ppf(a2p1)
    a2_norm_xp2 = norm_dist.ppf(a2p2)

    norm_diff = (a1_norm_xp1 + a1_norm_xp2) - (a2_norm_xp1 + a2_norm_xp2)

    a1_xp1 = stats.lognorm.ppf(a1p1, shape5, loc5, scale5)
    a1_xp2 = stats.lognorm.ppf(a1p2, shape5, loc5, scale5)
    a2_xp1 = stats.lognorm.ppf(a2p1, shape5, loc5, scale5)
    a2_xp2 = stats.lognorm.ppf(a2p2, shape5, loc5, scale5)

    xp_diff = (a1_xp1 + a1_xp2) - (a2_xp1 + a2_xp2)

    if norm_diff * xp_diff < 0:
        mismatches += 1

print("Error rate: ", mismatches / total_tests)

# Graph with same loc and scale
# pdf_2026 = stats.lognorm.pdf(xp_values_2026, shape6, loc6, scale6)
# pdf_2025 = fit_lognorm_mean_std(
#     target_mean=stats.lognorm.mean(shape5, loc=loc5, scale=scale5),
#     target_std=np.sqrt(stats.lognorm.var(shape5, loc=loc5, scale=scale5)),
# ).pdf(xp_values_2025)
# pdf_2025_scaled = fit_lognorm_mean_std(
#     target_mean=stats.lognorm.mean(shape6, loc=loc6, scale=scale6),
#     target_std=stats.lognorm.std(shape6, loc=loc6, scale=scale6)
#     / stats.lognorm.mean(shape6, loc=loc6, scale=scale6)
#     * stats.lognorm.mean(shape5, loc=loc5, scale=scale5),
# ).pdf(xp_values_2025)

# x = np.linspace(xp_values_2026.min(), xp_values_2026.max(), 100)

# print("CV 2025:", stats.lognorm.std(shape5, loc=loc5, scale=scale5) / stats.lognorm.mean(shape5, loc=loc5, scale=scale5))
# print("CV 2026:", stats.lognorm.std(shape6, loc=loc6, scale=scale6) / stats.lognorm.mean(shape6, loc=loc6, scale=scale6))

# plt.plot(xp_values_2025, pdf_2025, "g", alpha=0.6, label="2025")
# plt.plot(xp_values_2026, pdf_2026, "b", alpha=0.6, label="2026")
# plt.plot(xp_values_2025, pdf_2025_scaled, "r", alpha=0.6, label="2025 Scaled")
# plt.title("Lognormal Distribution with Same loc and scale")
# plt.legend()
# plt.tight_layout(pad=2.0)
# plt.savefig("results/xp-distribution/xp-standardized-lognorm.png")
# plt.close()
