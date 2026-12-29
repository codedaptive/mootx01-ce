// recall_router.rs — estate recall route list: one ordered list consulted once
// per recall before the directive is read. Route 1 is the cross-encoder
// conversation path gated on `cross_encoder_routing`.

mod apply_recall_routes;
mod conversation_cues;
mod cross_encoder_route;
mod cross_encoder_route_reason;
mod is_conversation_question;
mod recall_route;
mod recall_routes;

pub use apply_recall_routes::apply_recall_routes;
pub use conversation_cues::CONVERSATION_CUES;
pub use cross_encoder_route::CROSS_ENCODER_ROUTE;
pub use cross_encoder_route_reason::CROSS_ENCODER_ROUTE_REASON;
pub use is_conversation_question::is_conversation_question;
pub use recall_route::RecallRoute;
pub use recall_routes::RECALL_ROUTES;
