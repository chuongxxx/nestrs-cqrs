use cqrs::{CommandBus, CqrsModule, EventBus, QueryBus};
use nest_core::{
    Injectable, Module, NestFactory, NestFactoryOptions,
    injector::instance_wrapper::InjectionToken, interfaces::NativeModule,
};
use std::sync::{Arc, Mutex};

struct HandlerFacade {
    commands: Arc<Mutex<CommandBus>>,
    queries: Arc<Mutex<QueryBus>>,
    events: Arc<Mutex<EventBus>>,
}

#[Injectable]
impl HandlerFacade {
    fn new(
        commands: Arc<Mutex<CommandBus>>,
        queries: Arc<Mutex<QueryBus>>,
        events: Arc<Mutex<EventBus>>,
    ) -> Self {
        Self {
            commands,
            queries,
            events,
        }
    }
}

#[Module(imports = [CqrsModule], providers = [HandlerFacade])]
#[derive(Default)]
struct Feature;

#[tokio::test]
async fn imports_cqrs_by_type_and_injects_its_public_buses() {
    let app = NestFactory::createApplicationContext(
        &Feature::definition(),
        NestFactoryOptions::embedded(),
    )
    .await
    .unwrap();
    let instance = app
        .get(&InjectionToken::of::<HandlerFacade>(), None)
        .unwrap()
        .one()
        .unwrap()
        .downcast::<HandlerFacade>()
        .unwrap();
    assert!(instance.commands.try_lock().is_ok());
    assert!(instance.queries.try_lock().is_ok());
    assert!(instance.events.try_lock().is_ok());
    app.close(None).await.unwrap();
}
