use std::time::Duration;

use maiko::{Actor, Context, Envelope, Result, StepAction};

use crate::event::SimEvent;

/// World coordinator - drives simulation ticks
pub struct World {
    ctx: Context<SimEvent>,
    tick: u64,
    max_ticks: Option<u64>,
    tick_interval: Duration,
}

impl World {
    pub fn new(ctx: Context<SimEvent>, max_ticks: Option<u64>, tick_interval: Duration) -> Self {
        Self {
            ctx,
            tick: 0,
            max_ticks,
            tick_interval,
        }
    }
}

impl Actor for World {
    type Event = SimEvent;

    async fn on_start(&mut self) -> Result<()> {
        tracing::info!("World started, tick interval: {:?}", self.tick_interval);
        Ok(())
    }

    async fn handle_event(&mut self, envelope: &Envelope<Self::Event>) -> Result<()> {
        if let SimEvent::Shutdown = envelope.event() {
            tracing::info!("World received shutdown at tick {}", self.tick);
            self.ctx.stop();
        }
        Ok(())
    }

    async fn step(&mut self) -> Result<StepAction> {
        self.tick += 1;

        if let Some(max) = self.max_ticks {
            if self.tick > max {
                tracing::info!("World completed {} ticks, shutting down", max);
                let _ = self.ctx.send(SimEvent::Shutdown).await;
                return Ok(StepAction::Never);
            }
        }

        if self.tick.is_multiple_of(100) {
            tracing::debug!("Tick {}", self.tick);
        }

        let _ = self.ctx.send(SimEvent::Tick { tick: self.tick }).await;

        Ok(StepAction::Backoff(self.tick_interval))
    }
}
