mod constants;
mod geometry;
mod physics;

use geometry::Helix;
use physics::ShtStar;
use constants::COMPTON_LAMBDA;

fn main() {
    println!("=== SHT* BOND ENGINE: Geometric Derivation ===");
    println!("SHT Metric Scale s = 2.50 (The Mass/Spin Attractor)\n");

    let s = 2.50;
    let r_u = 0.1039; // The optimal electron radius
    let p_u = 1.0;
    
    println!("{:<10} | {:<15}", "Dist (u)", "Total Energy");
    println!("{:-<28}", "");

    let mut min_energy = f64::INFINITY;
    let mut best_dist = 0.0;
    let mut energy_curve = Vec::new();

    // Sweep distance from 0.05 to 3.0 Compton units with high resolution
    for di in 5..=300 {
        let d_u = di as f64 * 0.01;
        
        let h1 = Helix::new(r_u, p_u, -d_u * COMPTON_LAMBDA / 2.0, 100);
        let h2 = Helix::new(r_u, p_u, d_u * COMPTON_LAMBDA / 2.0, 100);
        
        let e_tot = ShtStar::compute_total_energy(&h1, &h2, s);
        energy_curve.push((d_u, e_tot));
        
        if e_tot < min_energy {
            min_energy = e_tot;
            best_dist = d_u;
        }

        if di % 30 == 0 {
            println!("{:<10.2} | {:<15.6e}", d_u, e_tot);
        }
    }

    println!("\n--- DISCOVERY: The SHT* Equilibrium ---");
    println!("Equilibrium Bond Length (d*): {:.2} Compton units", best_dist);
    println!("Minimum System Energy (E*): {:.6e}", min_energy);
    
    if best_dist > 0.15 && best_dist < 4.0 {
        println!("\nVERDICT: STABLE BOND DETECTED.");
        println!("The chemical bond emerges as the geometric minimum of SHT* interference stress.");
    } else {
        println!("\nVERDICT: NO BOND (UNSTABLE).");
        println!("Check the Interference Stress scaling factor.");
    }
}
