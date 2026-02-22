pub mod config;
pub mod event;
pub mod field;
pub mod particle;
pub mod stats;
pub mod topic;
pub mod world;

use maiko::{Subscribe, Supervisor};

use crate::{
    config::SimConfig, event::SimEvent, field::Field, particle::Particle, stats::Stats,
    topic::SimTopic, world::World,
};

/// Build and run a particle swarm simulation
pub struct Simulation {
    config: SimConfig,
}

impl Simulation {
    pub fn new(config: SimConfig) -> Self {
        Self { config }
    }

    /// Build the supervisor with all actors
    pub fn build(&self) -> eyre::Result<Supervisor<SimEvent, SimTopic>> {
        let mut sup = Supervisor::default();
        let config = self.config.clone();

        // World coordinator - sends ticks, receives shutdown
        sup.add_actor(
            "World",
            |ctx| World::new(ctx, config.max_ticks, config.tick_interval),
            &[SimTopic::Control],
        )?;

        // Field aggregator - collects positions, broadcasts center of mass
        sup.add_actor(
            "Field",
            |ctx| Field::new(ctx, config.particle_count as usize),
            &[SimTopic::Control, SimTopic::Spatial],
        )?;

        // Stats collector - tracks all events
        sup.add_actor(
            "Stats",
            |ctx| Stats::new(ctx, config.particle_count),
            Subscribe::all(),
        )?;

        // Create particles
        let particle_topics = if config.peer_to_peer {
            // Peer-to-peer: particles receive all positions (O(N²))
            vec![SimTopic::Control, SimTopic::Spatial, SimTopic::Field]
        } else {
            // Field mode: particles only receive field summary (O(N))
            vec![SimTopic::Control, SimTopic::Field]
        };

        for id in 0..config.particle_count {
            let cfg = config.clone();
            let name = format!("Particle-{}", id);
            sup.add_actor(
                name.as_str(),
                move |ctx| Particle::new(ctx, id, cfg),
                particle_topics.as_slice(),
            )?;
        }

        tracing::info!(
            "Simulation built: {} particles, peer_to_peer={}, max_ticks={:?}",
            config.particle_count,
            config.peer_to_peer,
            config.max_ticks
        );

        Ok(sup)
    }

    /// Build and run the simulation to completion
    pub async fn run(&self) -> eyre::Result<()> {
        let mut sup = self.build()?;
        sup.start().await?;

        // Calculate expected duration with some buffer
        let ticks = self.config.max_ticks.unwrap_or(1000);
        let duration = self.config.tick_interval * (ticks as u32 + 10);
        tokio::time::sleep(duration).await;

        sup.stop().await?;
        Ok(())
    }
}

/// Quick helper to run a simulation with given config
pub async fn run_simulation(config: SimConfig) -> eyre::Result<()> {
    Simulation::new(config).run().await
}
