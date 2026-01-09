# SHT Technical Lexicon: Defining the Metric Universe

This document provides a rigorous, first-principles definition of the three core parameters governing the Shape-Height Transform (SHT) physical framework: **Alpha ($\alpha$)**, **Omega ($\Omega$)**, and **Kappa ($\kappa$)**.

## 1. Kappa ($\kappa$): The Differential DNA
**Definition**: Geometric Curvature. 
**Mathematical Form**: 
For a complex polylogarithmic boundary $\gamma_s(t) = \text{Li}_s(e^{it})$:
$$\kappa_s(t) = \frac{|\Im(\gamma'_s(t) \bar{\gamma''_s}(t))|}{|\gamma'_s(t)|^3} = \frac{|\Re(\text{Li}_{s-1}(e^{it}) \bar{\text{Li}}_{s-2}(e^{it}))|}{|\text{Li}_{s-1}(e^{it})|^3}$$

**Dimensionality**: $[L^{-1}]$
**Physical Significance**:
- **Identity**: $\kappa$ is the "Geometric DNA" of the particle.
- **Spin**: The alignment of particle spin ($\hbar/2$) is a strictly geometric consequence of the $\kappa^2$ distribution at $s=2.5$.
- **Bending Energy**: Total particle mass is proportional to the integrated squared curvature: $E_{bend} = \gamma \int \kappa^2 ds$.

---

## 2. Omega ($\Omega$): Geometric Roughness
**Definition**: Informational Entropy / Boundary Complexity.
**Mathematical Form**: 
Defined as the variance of the curvature across the boundary or the high-order moment flux:
$$\Omega = \oint \left| \frac{d\kappa}{ds} \right| ds$$
In SHT, $\Omega_s$ specifically refers to the polylogarithmic domain $\text{Li}_s(D)$.

**Dimensionality**: $[L^{-1}]$ or Dimensionless (if normalized by perimeter).
**Physical Significance**:
- **Friction**: High $\Omega$ correlates with "Geometric Friction" (repulsion at $s=3$).
- **Roughness Profile**: In biophysics (DNA/Protein), $\Omega$ determines hydration grooves and binding specificity.
- **Complexity Threshold**: As $s \to 3$, $\Omega$ diverges logarithmically, signaling the transition to quark-like confinement.

---

## 3. Alpha ($\alpha$): Metric Energy Density
**Definition**: The Bulk/Area Energy Coefficient.
**Mathematical Form**: 
From the gravitational energy functional:
$$E_{grav}(s) = \alpha \text{Area}(\Omega_s) + \beta L(s) + \gamma E_{bend}(s)$$
Substituting the exact SHT Area identity:
$$E_{area} = \alpha \pi \zeta(2s-1)$$

**Dimensionality**: $[E \cdot L^{-2}]$ (Energy per unit Geometric Area).
**Physical Significance**:
- **Metric Mass**: $\alpha$ determines the energy cost of "Geometric Occupancy."
- **Vacuum Interaction**: Represents the interaction with the underlying metric field ("Geometric Vacuum Pressure").
- **Scale Stability**: Balances the bending energy to create the $s=2.5$ mass-attractor basin.

---

## Summary Mapping
| Parameter | Math Role | Physical Identity | Context |
| :--- | :--- | :--- | :--- |
| **$\kappa$** | Derivative | **Differential Force** | Spin, Curvature, Boson Singularity |
| **$\Omega$** | Integral Variance | **Entropic Surface** | Roughness, Friction, Confinement |
| **$\alpha$** | Scalar Scaling | **Bulk Energy** | Geometric Mass, Energy Density |
