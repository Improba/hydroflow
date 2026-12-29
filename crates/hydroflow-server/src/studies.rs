use crate::{Service, runs};
use axum::{
    body::Bytes,
    extract::State,
    routing::{MethodRouter, on},
};
use hydroflow_app::operations::Operation;

pub fn validate(op: Operation) -> MethodRouter<Service> {
    on(
        runs::method(op),
        move |State(service): State<Service>, body: Bytes| async move {
            runs::invoke(service, op, body.to_vec()).await
        },
    )
}
