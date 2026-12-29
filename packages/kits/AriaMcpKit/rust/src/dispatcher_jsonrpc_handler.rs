use crate::dispatcher::Dispatcher;

pub(crate) struct DispatcherJSONRPCHandler<'a>(pub(crate) &'a Dispatcher);
