import numpy as np
import matplotlib.pyplot as plt
from scipy.special import zeta
import os

def plot_bosons():
    s_vals = [1.05, 1.5, 2.0, 2.5] # 1.05 as proxy for 1.0 limit
    labels = ["Photon (s->1.0)", "Transient (s=1.5)", "Graviton (s=2.0)", "Electron (s=2.5)"]
    colors = ['yellow', 'green', 'blue', 'red']
    
    fig, axes = plt.subplots(1, 4, figsize=(20, 5))
    
    t = np.linspace(0, 2*np.pi, 500)
    
    for i, s in enumerate(s_vals):
        # polylog boundary approximation: r(t) = |Li_s(e^it)|
        # Simplified for visualization: r ~ 1 / (1 + cos(t))^(s-1)
        r = 1.0 / (np.abs(1.01 + np.cos(t)))**(s/2.0)
        
        x = r * np.cos(t)
        y = r * np.sin(t)
        
        axes[i].plot(x, y, color=colors[i], lw=2)
        axes[i].fill(x, y, color=colors[i], alpha=0.3)
        axes[i].set_title(f"{labels[i]}\nArea ~ Zeta({2*s-1:.1f})")
        axes[i].set_aspect('equal')
        axes[i].axis('off')

    # Main Metric Staircase Plot
    plt.figure(figsize=(10, 6))
    s_fine = np.linspace(0.8, 3.5, 200)
    area = np.pi * zeta(2*s_fine - 1)
    
    plt.plot(s_fine, area, color='purple', lw=3)
    plt.axvline(1.0, color='yellow', linestyle='--', label='Photon (Infinite Reach)')
    plt.axvline(2.0, color='blue', linestyle='--', label='Graviton (Singularity)')
    plt.axvline(2.5, color='red', linestyle='--', label='Electron (Mass Birth)')
    
    plt.yscale('log')
    plt.xlabel("SHT Metric Index (s)")
    plt.ylabel("Geometric Area (Log Scale)")
    plt.title("The SHT Metric Staircase: Force-to-Matter Transition")
    plt.legend()
    plt.grid(True, which="both", ls="-", alpha=0.5)

    save_path = "sht_boson_staircase.png"
    plt.savefig(save_path, dpi=150)
    print(f"Saved visualization to {os.path.abspath(save_path)}")
    plt.close()

if __name__ == "__main__":
    plot_bosons()
