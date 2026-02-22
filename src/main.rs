use std::env;

use maiko_sim::{config::SimConfig, run_simulation};
use tracing_subscriber::{fmt, prelude::*, EnvFilter};

#[tokio::main]
async fn main() -> eyre::Result<()> {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(fmt::layer())
        .with(EnvFilter::from_default_env().add_directive("maiko_sim=info".parse()?))
        .init();

    let args: Vec<String> = env::args().collect();
    let size = args.get(1).map(|s| s.as_str()).unwrap_or("medium");
    let peer_mode = args.iter().any(|a| a == "--peer" || a == "-p");

    let config = match size {
        "tiny" => SimConfig::small().with_particles(5).with_max_ticks(20),
        "small" => SimConfig::small(),
        "medium" => SimConfig::medium(),
        "large" => SimConfig::large(),
        "massive" => SimConfig::massive(),
        "stress" => SimConfig {
            particle_count: 10_000,
            max_ticks: Some(20),
            tick_interval: std::time::Duration::from_millis(200),
            ..Default::default()
        },
        other => {
            // Try to parse as number
            if let Ok(count) = other.parse::<u32>() {
                SimConfig::default()
                    .with_particles(count)
                    .with_max_ticks(100)
            } else {
                eprintln!("Unknown size: {}. Use: tiny, small, medium, large, massive, stress, or a number", other);
                eprintln!("Options:");
                eprintln!("  --peer, -p   Enable peer-to-peer mode (O(N²) messages)");
                return Ok(());
            }
        }
    };

    let config = if peer_mode {
        config.with_peer_to_peer()
    } else {
        config
    };

    println!("╔══════════════════════════════════════════════════════════════╗");
    println!("║                   Maiko Swarm Simulation                     ║");
    println!("╠══════════════════════════════════════════════════════════════╣");
    println!(
        "║ Particles:      {:>6}                                       ║",
        config.particle_count
    );
    println!(
        "║ Max ticks:      {:>6}                                       ║",
        config
            .max_ticks
            .map(|t| t.to_string())
            .unwrap_or_else(|| "∞".to_string())
    );
    println!(
        "║ Tick interval:  {:>6} ms                                    ║",
        config.tick_interval.as_millis()
    );
    println!(
        "║ Mode:           {:>6}                                       ║",
        if config.peer_to_peer { "peer" } else { "field" }
    );
    println!("╚══════════════════════════════════════════════════════════════╝");
    println!();

    if config.peer_to_peer {
        let msgs_per_tick = config.particle_count as u64 * config.particle_count as u64;
        println!(
            "⚠️  Peer-to-peer mode: ~{} messages per tick",
            msgs_per_tick
        );
        println!();
    }

    run_simulation(config).await?;

    println!("\nSimulation complete!");
    Ok(())
}
