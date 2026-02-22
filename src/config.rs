use std::time::Duration;

/// Simulation configuration
#[derive(Debug, Clone)]
pub struct SimConfig {
    /// Number of particles
    pub particle_count: u32,
    /// World size (square)
    pub world_size: f32,
    /// Maximum ticks (None = run forever)
    pub max_ticks: Option<u64>,
    /// Tick interval
    pub tick_interval: Duration,

    // Physics
    /// Maximum particle speed
    pub max_speed: f32,
    /// Radius for separation behavior
    pub separation_radius: f32,
    /// Radius for cohesion behavior
    pub cohesion_radius: f32,
    /// Separation force strength
    pub separation_strength: f32,
    /// Cohesion force strength
    pub cohesion_strength: f32,
    /// Field attraction strength (non-peer mode)
    pub field_attraction: f32,

    // Mode
    /// If true, particles receive all other positions (O(N²) messages)
    /// If false, particles only receive FieldState summary (O(N) messages)
    pub peer_to_peer: bool,
}

impl Default for SimConfig {
    fn default() -> Self {
        Self {
            particle_count: 100,
            world_size: 1000.0,
            max_ticks: Some(500),
            tick_interval: Duration::from_millis(16), // ~60 fps

            max_speed: 5.0,
            separation_radius: 20.0,
            cohesion_radius: 50.0,
            separation_strength: 0.5,
            cohesion_strength: 0.1,
            field_attraction: 0.05,

            peer_to_peer: false,
        }
    }
}

impl SimConfig {
    /// Small simulation for quick tests
    pub fn small() -> Self {
        Self {
            particle_count: 10,
            max_ticks: Some(100),
            ..Default::default()
        }
    }

    /// Medium simulation
    pub fn medium() -> Self {
        Self {
            particle_count: 100,
            max_ticks: Some(500),
            ..Default::default()
        }
    }

    /// Large simulation - stress test
    pub fn large() -> Self {
        Self {
            particle_count: 1000,
            max_ticks: Some(100),
            tick_interval: Duration::from_millis(50),
            ..Default::default()
        }
    }

    /// Massive simulation - serious stress test
    pub fn massive() -> Self {
        Self {
            particle_count: 5000,
            max_ticks: Some(50),
            tick_interval: Duration::from_millis(100),
            ..Default::default()
        }
    }

    /// Enable peer-to-peer mode (O(N²) messages)
    pub fn with_peer_to_peer(mut self) -> Self {
        self.peer_to_peer = true;
        self
    }

    /// Set particle count
    pub fn with_particles(mut self, count: u32) -> Self {
        self.particle_count = count;
        self
    }

    /// Set max ticks
    pub fn with_max_ticks(mut self, ticks: u64) -> Self {
        self.max_ticks = Some(ticks);
        self
    }

    /// Run forever
    pub fn run_forever(mut self) -> Self {
        self.max_ticks = None;
        self
    }
}
