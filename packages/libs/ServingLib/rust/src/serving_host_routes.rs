use loopback_http::{HTTPRequest, HTTPResponse};

pub trait ServingHostRoutes: Send + Sync {
    fn get(&self, request: &HTTPRequest) -> Option<HTTPResponse>;
    fn post(&self, request: &HTTPRequest) -> Option<HTTPResponse>;
}
