pub trait DomainEvent {
    fn event_name(&self) -> &'static str;
}

pub struct DomainEvents<E: DomainEvent> {
    events: Vec<E>,
}

impl<E: DomainEvent> DomainEvents<E> {
    pub fn new() -> Self {
        Self { events: Vec::new() }
    }

    pub fn record(&mut self, event: E) {
        self.events.push(event);
    }

    pub fn pull(&mut self) -> Vec<E> {
        std::mem::take(&mut self.events)
    }
}

impl<E: DomainEvent> Default for DomainEvents<E> {
    fn default() -> Self {
        Self::new()
    }
}
