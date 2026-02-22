use maiko::Topic;

use crate::event::SimEvent;

/// Topics for routing simulation events
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SimTopic {
    /// Control messages (Tick, Shutdown)
    Control,
    /// Spatial updates (Position) - high volume
    Spatial,
    /// Aggregated field state
    Field,
    /// Statistics and metrics
    Stats,
}

impl Topic<SimEvent> for SimTopic {
    fn from_event(event: &SimEvent) -> Self {
        match event {
            SimEvent::Tick { .. } | SimEvent::Shutdown => SimTopic::Control,
            SimEvent::Position { .. } => SimTopic::Spatial,
            SimEvent::FieldState { .. } => SimTopic::Field,
            SimEvent::Stats { .. } => SimTopic::Stats,
        }
    }
}
