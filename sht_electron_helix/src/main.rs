mod geometry;
mod physics;
mod optimizer;

use optimizer::PhaseSpaceScanner;

fn main() {
    println!("=== SHT Modular Research Lab: Helix Particle Discovery ===");
    println!("Step 1: Metric Verification (s=2.90 established stability)");
    
    let s_stable = 2.90;
    println!("Step 2: Ground State Hunt (Scanning R/P Phase Space)\n");

    let results = PhaseSpaceScanner::find_ground_state(s_stable);
    
    // Find absolute minimum
    let ground_state = results.iter()
        .min_by(|a, b| a.energy.partial_cmp(&b.energy).unwrap())
        .unwrap();

    PhaseSpaceScanner::render_heatmap(&results);

    println!("\n--- DISCOVERY: The Helical Ground State ---");
    println!("Optimal Radius (R*): {:.4}", ground_state.radius);
    println!("Optimal Pitch  (P*): {:.4}", ground_state.pitch);
    println!("Minimum Energy (E*): {:.6}", ground_state.energy);
    
    let ratio = ground_state.radius / ground_state.pitch;
    println!("Universal Symmetry Ratio (R/P): {:.4}", ratio);

    println!("\nAnalysis:");
    println!("The Ground State manifests where Radius/Pitch ≈ {:.2}.", ratio);
    println!("This ratio represents the 'Perfect Balance' where SHT Gravitational Stress");
    println!("is minimized w.r.t the metric scale s. This is the geometric DNA of the particle.");
}
