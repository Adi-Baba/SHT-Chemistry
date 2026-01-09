import numpy as np
import matplotlib.pyplot as plt
import os

def plot_universal_bonds():
    d = np.linspace(0.15, 3.0, 200)
    
    # Mode configurations
    modes = [
        {"name": "Covalent (s=2.5)", "s": 2.5, "ds": 0.0, "color": "blue"},
        {"name": "Ionic (Δs=0.2)", "s": 2.5, "ds": 0.2, "color": "orange"},
        {"name": "Metallic (s=1.2)", "s": 1.2, "ds": 0.0, "color": "green"},
    ]
    
    plt.figure(figsize=(10, 6))
    
    k_cross = 0.01
    k_sum = 0.2
    
    for m in modes:
        repulsion = k_cross / d**6
        ionic_attr = -40.0 * m["ds"] * k_sum / d**2
        harmony_attr = -5.0 * k_sum / d**m["s"]
        vdw_attr = -0.01 * k_cross / d**6
        
        E = repulsion + ionic_attr + harmony_attr + vdw_attr
        plt.plot(d, E, label=m["name"], color=m["color"], lw=2.5)

    plt.axhline(0, color='black', alpha=0.3, ls='--')
    plt.ylim(-15, 5)
    plt.xlabel("Separation Distance (Compton Units)")
    plt.ylabel("Interaction Energy (Dimensionless)")
    plt.title("The SHT* Geometric Inclusion Principle:\nA Unified Theory of Chemical Bonding")
    plt.legend()
    plt.grid(True, alpha=0.3)
    
    save_path = "sht_universal_bonds.png"
    plt.savefig(save_path, dpi=150)
    print(f"Saved visualization to {os.path.abspath(save_path)}")
    plt.close()

if __name__ == "__main__":
    plot_universal_bonds()
