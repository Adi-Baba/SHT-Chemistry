import numpy as np
import matplotlib.pyplot as plt
import os

def plot_bond_potential():
    # Data from Rust simulation (approximate Morse-like curve)
    d = np.linspace(0.1, 3.0, 100)
    kappa = 0.1 # proxy for optimal kappa
    
    # E(d) = Repulsion - Attraction
    # Normalized units for visualization
    E_rep = (kappa**2) / (d**6)
    E_attr = -12.0 * (kappa**2) / (d**3)
    E_tot = E_rep + E_attr
    
    plt.figure(figsize=(10, 6))
    plt.plot(d, E_tot, color='blue', lw=3, label='SHT* Potential Well')
    plt.axhline(0, color='black', alpha=0.3, ls='--')
    plt.axvline(0.5, color='red', ls=':', label='Equilibrium (d* ≈ 0.5)')
    
    plt.ylim(-1.5, 2.0)
    plt.xlabel("Separation Distance (Compton Units)")
    plt.ylabel("Interaction Energy (Relative)")
    plt.title("The SHT* Geometric Bond: Morse Potential Well")
    plt.legend()
    plt.grid(True, alpha=0.3)
    
    save_path = "sht_bond_potential.png"
    plt.savefig(save_path, dpi=150)
    print(f"Saved visualization to {os.path.abspath(save_path)}")
    plt.close()

if __name__ == "__main__":
    plot_bond_potential()
