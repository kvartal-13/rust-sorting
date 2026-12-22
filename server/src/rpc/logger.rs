use std::time::Duration;
use tower_http::classify::{GrpcErrorsAsFailures, SharedClassifier};
use tower_http::trace::TraceLayer;
use tracing::{Level, Span};

pub fn init() {
    tracing_subscriber::fmt()
        .compact()
        .with_target(false)
        .without_time()
        .with_max_level(Level::INFO)
        .init();
}

pub fn grpc_trace_layer<ReqB, ResB>() -> TraceLayer<
    SharedClassifier<GrpcErrorsAsFailures>,
    fn(&http::Request<ReqB>) -> Span,
    (),
    fn(&http::Response<ResB>, Duration, &Span),
> {
    TraceLayer::new_for_grpc()
        .make_span_with(make_span as fn(&http::Request<ReqB>) -> Span)
        .on_request(())
        .on_response(on_response as fn(&http::Response<ResB>, Duration, &Span))
}

fn make_span<B>(req: &http::Request<B>) -> Span {
    if req.method() == http::Method::OPTIONS {
        return Span::none();
    }
    let method = req.uri().path().rsplit('/').next().unwrap_or("");
    tracing::info_span!("rpc", %method)
}

fn on_response<B>(_res: &http::Response<B>, latency: Duration, span: &Span) {
    if span.is_none() {
        return;
    }
    tracing::info!("done ({}ms)", latency.as_millis());
}
