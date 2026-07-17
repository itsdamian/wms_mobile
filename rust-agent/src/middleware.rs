// Security middleware for localhost-only access
use actix_web::{
    body::EitherBody,
    dev::{forward_ready, Service, ServiceRequest, ServiceResponse, Transform},
    Error, HttpResponse,
};
use futures_util::future::LocalBoxFuture;
use std::future::{ready, Ready};

/// Middleware that restricts access to localhost only
pub struct LocalhostOnly;

impl<S, B> Transform<S, ServiceRequest> for LocalhostOnly
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error>,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<EitherBody<B>>;
    type Error = Error;
    type InitError = ();
    type Transform = LocalhostOnlyMiddleware<S>;
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(LocalhostOnlyMiddleware { service }))
    }
}

pub struct LocalhostOnlyMiddleware<S> {
    service: S,
}

impl<S, B> Service<ServiceRequest> for LocalhostOnlyMiddleware<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error>,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<EitherBody<B>>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    forward_ready!(service);

    fn call(&self, req: ServiceRequest) -> Self::Future {
        // Extract peer address before moving req
        let peer_addr = req.connection_info().peer_addr().map(|s| s.to_string());
        
        // Check if the request is from localhost
        let is_localhost = if let Some(addr) = &peer_addr {
            addr.starts_with("127.0.0.1") || 
            addr.starts_with("localhost") ||
            addr.starts_with("[::1]") || // IPv6 localhost with brackets
            addr.starts_with("::1") // IPv6 localhost without brackets
        } else {
            false
        };

        if !is_localhost {
            log::warn!("Rejected non-localhost request from: {:?}", peer_addr);
            
            let (req, _) = req.into_parts();
            let response = HttpResponse::Forbidden()
                .body("Access denied: Only localhost connections are allowed")
                .map_into_right_body();
            
            return Box::pin(async move {
                Ok(ServiceResponse::new(req, response))
            });
        }

        let fut = self.service.call(req);
        Box::pin(async move {
            let res = fut.await?;
            Ok(res.map_into_left_body())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::{test, web, App, HttpResponse};

    async fn test_handler() -> HttpResponse {
        HttpResponse::Ok().body("Success")
    }

    #[actix_web::test]
    async fn test_localhost_allowed() {
        let app = test::init_service(
            App::new()
                .wrap(LocalhostOnly)
                .route("/test", web::get().to(test_handler))
        ).await;

        let req = test::TestRequest::get()
            .uri("/test")
            .peer_addr("127.0.0.1:8080".parse().unwrap())
            .to_request();

        let resp = test::call_service(&app, req).await;
        assert!(resp.status().is_success());
        
        let body = test::read_body(resp).await;
        assert_eq!(body, "Success");
    }

    #[actix_web::test]
    async fn test_ipv6_localhost_allowed() {
        let app = test::init_service(
            App::new()
                .wrap(LocalhostOnly)
                .route("/test", web::get().to(test_handler))
        ).await;

        let req = test::TestRequest::get()
            .uri("/test")
            .peer_addr("[::1]:8080".parse().unwrap())
            .to_request();

        let resp = test::call_service(&app, req).await;
        assert!(resp.status().is_success());
    }

    #[actix_web::test]
    async fn test_non_localhost_rejected() {
        let app = test::init_service(
            App::new()
                .wrap(LocalhostOnly)
                .route("/test", web::get().to(test_handler))
        ).await;

        let req = test::TestRequest::get()
            .uri("/test")
            .peer_addr("192.168.1.100:8080".parse().unwrap())
            .to_request();

        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), actix_web::http::StatusCode::FORBIDDEN);
        
        let body = test::read_body(resp).await;
        let body_str = String::from_utf8(body.to_vec()).unwrap();
        assert!(body_str.contains("Access denied"));
    }

    #[actix_web::test]
    async fn test_external_ip_rejected() {
        let app = test::init_service(
            App::new()
                .wrap(LocalhostOnly)
                .route("/test", web::get().to(test_handler))
        ).await;

        let req = test::TestRequest::get()
            .uri("/test")
            .peer_addr("8.8.8.8:443".parse().unwrap())
            .to_request();

        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), actix_web::http::StatusCode::FORBIDDEN);
    }
}
