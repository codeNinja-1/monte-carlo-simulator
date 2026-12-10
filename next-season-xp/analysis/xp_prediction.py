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

def calculate_percentiles()