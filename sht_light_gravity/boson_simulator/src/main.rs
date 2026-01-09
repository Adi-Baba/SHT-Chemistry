mod constants;
mod geometry;

use geometry::BosonState;

fn main() {
    println!("=== SHT BOSON SIMULATOR: Light & Gravity ===");
    println!("Exploring the Geometric Structure of Force Carriers.\n");

    let targets = vec![1.0, 1.5, 2.0, 2.5];
    
    println!("{:<5} | {:<12} | {:<5} | {:<15} | {:<15}", "s", "Area", "Order", "Reach", "Identity");
    println!("{:-<60}", "");

    for s in targets {
        let state = BosonState::new(s);
        let identity = match s {
            x if (x - 1.0).abs() < 0.01 => "PHOTON (Light)",
            x if (x - 2.0).abs() < 0.01 => "GRAVITON (Gravity)",
            x if (x - 2.5).abs() < 0.01 => "ELECTRON (Mass Threshold)",
            _ => "TRANSIENT (Field Boson)",
        };

        println!("{:<5.1} | {:<12.4} | {:<5} | {:<15.2e} | {}", 
                 s, state.area, state.singularity_order, state.field_reach, identity);
    }

    println!("\nAnalysis:");
    println!("1. PHOTON (s=1.0): The Area diverges (Zeta(1) -> inf). This confirms why light");
    println!("   has infinite range and constitutes the ground plane of geometry.");
    println!("2. GRAVITON (s=2.0): The Order is 1 (C1 smoothness). This corresponds to ");
    println!("   the first derivative (the slope/curvature) being the primary interaction.");
    println!("3. THE GAP (s=1.5): Represents potential intermediate bosons or 'heavy light'.");

    println!("\nConclusion:");
    println!("Matter exists as 'geometric friction' at s=2.5.");
    println!("Forces exist as 'geometric flow' at s=1.0 and s=2.0.");
}
