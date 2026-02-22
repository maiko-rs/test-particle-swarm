use maiko::{Actor, Context, Envelope, Result, StepAction};
use rand::Rng;

use crate::{
    config::SimConfig,
    event::{SimEvent, Vec2},
};

/// A single particle in the swarm
pub struct Particle {
    ctx: Context<SimEvent>,
    id: u32,
    pos: Vec2,
    vel: Vec2,
    config: SimConfig,
    /// Accumulated positions from other particles (for peer-to-peer mode)
    neighbors: Vec<(u32, Vec2)>,
    /// Center of mass from field aggregator
    field_center: Option<Vec2>,
}

impl Particle {
    pub fn new(ctx: Context<SimEvent>, id: u32, config: SimConfig) -> Self {
        let mut rng = rand::thread_rng();
        let pos = Vec2::new(
            rng.gen_range(0.0..config.world_size),
            rng.gen_range(0.0..config.world_size),
        );
        let vel = Vec2::new(rng.gen_range(-1.0..1.0), rng.gen_range(-1.0..1.0));

        Self {
            ctx,
            id,
            pos,
            vel,
            config,
            neighbors: Vec::with_capacity(100),
            field_center: None,
        }
    }

    fn update_physics(&mut self) {
        // Apply forces based on mode
        if self.config.peer_to_peer {
            self.apply_peer_forces();
        } else if let Some(center) = self.field_center {
            self.apply_field_attraction(center);
        }

        // Add some random jitter
        let mut rng = rand::thread_rng();
        self.vel.x += rng.gen_range(-0.1..0.1);
        self.vel.y += rng.gen_range(-0.1..0.1);

        // Clamp velocity
        let speed = (self.vel.x * self.vel.x + self.vel.y * self.vel.y).sqrt();
        if speed > self.config.max_speed {
            self.vel = self.vel.normalized() * self.config.max_speed;
        }

        // Update position
        self.pos += self.vel;

        // Wrap around world boundaries
        self.pos.x = self.pos.x.rem_euclid(self.config.world_size);
        self.pos.y = self.pos.y.rem_euclid(self.config.world_size);

        // Clear neighbors for next tick
        self.neighbors.clear();
    }

    fn apply_peer_forces(&mut self) {
        let mut separation = Vec2::default();
        let mut cohesion = Vec2::default();
        let mut count = 0;

        for (other_id, other_pos) in &self.neighbors {
            if *other_id == self.id {
                continue;
            }

            let dist = self.pos.distance_to(other_pos);
            if dist < 0.001 {
                continue;
            }

            // Separation - avoid crowding
            if dist < self.config.separation_radius {
                let away = self.pos - *other_pos;
                separation += away.normalized() * (1.0 / dist);
            }

            // Cohesion - steer toward center of neighbors
            if dist < self.config.cohesion_radius {
                cohesion += *other_pos;
                count += 1;
            }
        }

        // Apply separation
        self.vel += separation * self.config.separation_strength;

        // Apply cohesion
        if count > 0 {
            let center = Vec2::new(cohesion.x / count as f32, cohesion.y / count as f32);
            let toward_center = center - self.pos;
            self.vel += toward_center.normalized() * self.config.cohesion_strength;
        }
    }

    fn apply_field_attraction(&mut self, center: Vec2) {
        let toward_center = center - self.pos;
        let dist = self.pos.distance_to(&center);
        if dist > 1.0 {
            self.vel += toward_center.normalized() * self.config.field_attraction;
        }
    }
}

impl Actor for Particle {
    type Event = SimEvent;

    async fn handle_event(&mut self, envelope: &Envelope<Self::Event>) -> Result<()> {
        match envelope.event() {
            SimEvent::Tick { .. } => {
                // Update physics and broadcast new position
                self.update_physics();
                let _ = self
                    .ctx
                    .send(SimEvent::Position {
                        id: self.id,
                        pos: self.pos,
                        vel: self.vel,
                    })
                    .await;
            }
            SimEvent::Position { id, pos, .. } if self.config.peer_to_peer => {
                // Collect neighbor positions for peer-to-peer mode
                if *id != self.id {
                    self.neighbors.push((*id, *pos));
                }
            }
            SimEvent::FieldState { center, .. } => {
                self.field_center = Some(*center);
            }
            SimEvent::Shutdown => {
                self.ctx.stop();
            }
            _ => {}
        }
        Ok(())
    }

    async fn step(&mut self) -> Result<StepAction> {
        Ok(StepAction::AwaitEvent)
    }
}
