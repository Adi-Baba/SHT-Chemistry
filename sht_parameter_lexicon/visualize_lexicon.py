import numpy as np
import matplotlib.pyplot as plt
from scipy.special import zeta
import os

def visualize_parameters():
    fig, axes = plt.subplots(1, 3, figsize=(18, 5))
    
    # 1. Kappa (Curvature)
    t = np.linspace(0, 2*np.pi, 200)
    kappa_vals = [0.1, 0.5, 1.0] # Representing different identities
    for k in kappa_vals:
        # Simplified helix projection for kappa viz
        r = 1.0/k
        x = r * np.cos(t)
        y = r * np.sin(t)
        axes[0].plot(x, y, label=f"kappa={k}")
    axes[0].set_title("Kappa (Curvature)\nGeometric Identity")
    axes[0].set_aspect('equal')
    axes[0].legend()

    # 2. Omega (Roughness)
    # Showing a circle vs a rough boundary
    t_fine = np.linspace(0, 2*np.pi, 500)
    for i, w in enumerate([0, 0.1, 0.3]):
        r_rough = 1.0 + w * np.sin(20*t_fine) # High-freq noise proxy for Omega
        x = r_rough * np.cos(t_fine)
        y = r_rough * np.sin(t_fine)
        axes[1].plot(x, y, label=f"Omega={w}")
    axes[1].set_title("Omega (Roughness)\nBoundary Complexity")
    axes[1].set_aspect('equal')
    axes[1].legend()

    # 3. Alpha (Area Scaling)
    s = np.linspace(2.2, 3.5, 100)
    areas = np.pi * zeta(2*s - 1)
    for a in [1.0, 5.0, 10.0]:
        axes[2].plot(s, a * areas, label=f"alpha={a}")
    axes[2].set_title("Alpha (Energy Density)\nBulk Scale")
    axes[2].set_yscale('log')
    axes[2].set_xlabel("s")
    axes[2].set_ylabel("Energy (Log)")
    axes[2].legend()

    plt.tight_layout()
    save_path = "sht_lexicon_viz.png"
    plt.savefig(save_path, dpi=150)
    print(f"Saved visualization to {os.path.abspath(save_path)}")
    plt.close()

if __name__ == "__main__":
    visualize_parameters()
