use crate::domain_event::DomainEvent;

pub trait AggregateRoot {
    type Event: DomainEvent;

    fn pull_domain_events(&mut self) -> Vec<Self::Event>;
}
