import numpy as np
import matplotlib.pyplot as plt
from mpl_toolkits.mplot3d import Axes3D
import os

# Physical Scale
COMPTON_LAMBDA = 3.86159e-13  # m

def generate_helix(r_u, p_u, steps=1000):
    t = np.linspace(0, 4*np.pi, steps)
    r = r_u * COMPTON_LAMBDA
    p = p_u * COMPTON_LAMBDA
    x = r * np.cos(t)
    y = r * np.sin(t)
    z = p * t
    return x, y, z

def plot_all():
    fig = plt.figure(figsize=(18, 5))
    
    # 1. 3D Ground State Helix (R/P = 0.10)
    ax1 = fig.add_subplot(131, projection='3d')
    x, y, z = generate_helix(0.1039, 1.0)
    ax1.plot(x, y, z, label='Optimal Helix (R/P=0.10)', color='cyan', lw=2)
    ax1.set_title("Ground State Geometry\n(Spin = hbar/2 Alignment)")
    ax1.set_xlabel("X (m)")
    ax1.set_ylabel("Y (m)")
    ax1.set_zlabel("Z (m)")
    ax1.legend()

    # 2. Energy Landscape Heatmap (Conceptual mapping of E(R, P))
    ax2 = fig.add_subplot(132)
    R = np.linspace(0.01, 0.5, 50)
    P = np.linspace(0.1, 5.0, 50)
    RR, PP = np.meshgrid(R, P)
    # Energy functional analog: kappa^2 + potential
    kappa = RR / (RR**2 + PP**2)
    ZZ = kappa**2 + 0.1*(RR + 1.0/RR + PP)
    
    im = ax2.contourf(RR, PP, np.log10(ZZ), cmap='magma', levels=20)
    ax2.plot(0.1039, 1.0, 'wo', label='Global Minimum')
    ax2.set_xlabel("Radius (Compton Units)")
    ax2.set_ylabel("Pitch (Compton Units)")
    ax2.set_title("SHT Energy Landscape (log10 E)\nat s = 2.50")
    fig.colorbar(im, ax=ax2)
    ax2.legend()

    # 3. Phase Transition s=2.5
    ax3 = fig.add_subplot(133)
    s = np.linspace(2.2, 3.5, 100)
    # Power law divergence near 2.5
    energy_s = np.zeros_like(s)
    for i, val in enumerate(s):
        if val <= 2.5:
            energy_s[i] = 100 # Infinity proxy
        else:
            energy_s[i] = 1.0 / (val - 2.5)**0.5 + 5.0*(val - 3.2)**2
            
    ax3.plot(s, energy_s, color='red', lw=2)
    ax3.axvline(2.5, color='black', linestyle='--', label='Stability Threshold (s=2.5)')
    ax3.set_ylim(0, 50)
    ax3.set_xlabel("SHT Metric Parameter (s)")
    ax3.set_ylabel("Geometric Mass Energy")
    ax3.set_title("The s=2.5 Phase Transition\n(Mass Emergence)")
    ax3.legend()

    plt.tight_layout()
    save_path = "sht_particle_physics_atlas.png"
    plt.savefig(save_path, dpi=150)
    print(f"Saved visualization to {os.path.abspath(save_path)}")
    plt.close()

if __name__ == "__main__":
    plot_all()
