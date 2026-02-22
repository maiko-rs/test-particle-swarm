use std::time::Instant;

use maiko::{Actor, Context, Envelope, Result, StepAction};

use crate::event::SimEvent;

/// Statistics collector - tracks event rates and performance
pub struct Stats {
    ctx: Context<SimEvent>,
    start_time: Option<Instant>,
    last_report_time: Instant,
    events_received: u64,
    events_since_last_report: u64,
    current_tick: u64,
    particle_count: u32,
    report_interval_ticks: u64,
}

impl Stats {
    pub fn new(ctx: Context<SimEvent>, particle_count: u32) -> Self {
        Self {
            ctx,
            start_time: None,
            last_report_time: Instant::now(),
            events_received: 0,
            events_since_last_report: 0,
            current_tick: 0,
            particle_count,
            report_interval_ticks: 50,
        }
    }

    fn report(&mut self) {
        let elapsed = self.last_report_time.elapsed();
        let events_per_sec = if elapsed.as_secs_f64() > 0.0 {
            self.events_since_last_report as f64 / elapsed.as_secs_f64()
        } else {
            0.0
        };

        let total_elapsed = self.start_time.map(|t| t.elapsed()).unwrap_or_default();

        tracing::info!(
            "Tick {}: {} events ({:.0} events/sec), total: {} events in {:.1}s",
            self.current_tick,
            self.events_since_last_report,
            events_per_sec,
            self.events_received,
            total_elapsed.as_secs_f64()
        );

        self.events_since_last_report = 0;
        self.last_report_time = Instant::now();
    }
}

impl Actor for Stats {
    type Event = SimEvent;

    async fn on_start(&mut self) -> Result<()> {
        self.start_time = Some(Instant::now());
        self.last_report_time = Instant::now();
        tracing::info!(
            "Stats collector started, tracking {} particles",
            self.particle_count
        );
        Ok(())
    }

    async fn handle_event(&mut self, envelope: &Envelope<Self::Event>) -> Result<()> {
        self.events_received += 1;
        self.events_since_last_report += 1;

        match envelope.event() {
            SimEvent::Tick { tick } => {
                self.current_tick = *tick;
                if *tick % self.report_interval_ticks == 0 {
                    self.report();
                }
            }
            SimEvent::Shutdown => {
                self.report();
                let total_elapsed = self.start_time.map(|t| t.elapsed()).unwrap_or_default();
                tracing::info!(
                    "Simulation complete: {} total events in {:.2}s ({:.0} events/sec avg)",
                    self.events_received,
                    total_elapsed.as_secs_f64(),
                    self.events_received as f64 / total_elapsed.as_secs_f64()
                );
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
