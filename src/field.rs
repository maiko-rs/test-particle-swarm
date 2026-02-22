use maiko::{Actor, Context, Envelope, Result, StepAction};

use crate::event::{SimEvent, Vec2};

/// Field aggregator - collects positions and broadcasts center of mass
pub struct Field {
    ctx: Context<SimEvent>,
    positions: Vec<Vec2>,
    current_tick: u64,
    last_broadcast_tick: u64,
}

impl Field {
    pub fn new(ctx: Context<SimEvent>, capacity: usize) -> Self {
        Self {
            ctx,
            positions: Vec::with_capacity(capacity),
            current_tick: 0,
            last_broadcast_tick: 0,
        }
    }

    fn compute_center(&self) -> Vec2 {
        if self.positions.is_empty() {
            return Vec2::default();
        }

        let sum = self
            .positions
            .iter()
            .fold(Vec2::default(), |acc, p| acc + *p);

        Vec2::new(
            sum.x / self.positions.len() as f32,
            sum.y / self.positions.len() as f32,
        )
    }

    async fn broadcast_field_state(&mut self) {
        let center = self.compute_center();
        let count = self.positions.len() as u32;

        let _ = self
            .ctx
            .send(SimEvent::FieldState {
                tick: self.current_tick,
                center,
                count,
            })
            .await;

        self.last_broadcast_tick = self.current_tick;
        self.positions.clear();
    }
}

impl Actor for Field {
    type Event = SimEvent;

    async fn handle_event(&mut self, envelope: &Envelope<Self::Event>) -> Result<()> {
        match envelope.event() {
            SimEvent::Tick { tick } => {
                // New tick - broadcast accumulated state from previous tick
                if self.current_tick > 0 && self.current_tick != self.last_broadcast_tick {
                    self.broadcast_field_state().await;
                }
                self.current_tick = *tick;
            }
            SimEvent::Position { pos, .. } => {
                self.positions.push(*pos);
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
