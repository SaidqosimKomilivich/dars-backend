/// Security Layer 1: Security Headers Middleware
///
/// Qatlam: HTTP Middleware — BARCHA so'rovlarga qo'shiladi
/// Maqsad: Browser'ga server-side xavfsizlik ko'rsatmalari berish
///
/// Headers:
///   Content-Security-Policy (CSP)  → XSS hujumlarini bloklash
///   X-Frame-Options                → Clickjacking oldini olish
///   X-Content-Type-Options         → MIME sniffing oldini olish
///   Strict-Transport-Security      → HTTPS enforcement (HSTS)
///   Referrer-Policy                → Referrer ma'lumotni cheklash
///   Permissions-Policy             → Browser feature restriction
///   X-XSS-Protection               → Legacy browser XSS filter

use actix_web::{
    dev::{forward_ready, Service, ServiceRequest, ServiceResponse, Transform},
    Error,
};
use futures_util::future::LocalBoxFuture;
use std::{
    future::{ready, Ready},
    rc::Rc,
};

pub struct SecurityHeaders {
    is_production: bool,
}

impl SecurityHeaders {
    pub fn new(is_production: bool) -> Self {
        Self { is_production }
    }
}

impl<S, B> Transform<S, ServiceRequest> for SecurityHeaders
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type InitError = ();
    type Transform = SecurityHeadersMiddleware<S>;
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(SecurityHeadersMiddleware {
            service: Rc::new(service),
            is_production: self.is_production,
        }))
    }
}

pub struct SecurityHeadersMiddleware<S> {
    service: Rc<S>,
    is_production: bool,
}

impl<S, B> Service<ServiceRequest> for SecurityHeadersMiddleware<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    forward_ready!(service);

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let svc = self.service.clone();
        let is_production = self.is_production;

        Box::pin(async move {
            let mut res = svc.call(req).await?;
            let headers = res.headers_mut();

            // Content-Security-Policy
            // script-src, style-src ni kerak bo'lsa 'nonce-{random}' bilan kengaytiring
            let csp = if is_production {
                "default-src 'self'; \
                 script-src 'self'; \
                 style-src 'self' 'unsafe-inline' https://fonts.googleapis.com; \
                 font-src 'self' https://fonts.gstatic.com; \
                 img-src 'self' data: blob:; \
                 media-src 'self' blob:; \
                 connect-src 'self'; \
                 object-src 'none'; \
                 frame-ancestors 'none'; \
                 base-uri 'self'; \
                 form-action 'self';"
            } else {
                // Development: birozgina yumshoqroq
                "default-src 'self' 'unsafe-inline' 'unsafe-eval' *; object-src 'none';"
            };

            headers.insert(
                actix_web::http::header::HeaderName::from_static("content-security-policy"),
                actix_web::http::header::HeaderValue::from_str(csp).unwrap(),
            );

            // Clickjacking himoya
            headers.insert(
                actix_web::http::header::HeaderName::from_static("x-frame-options"),
                actix_web::http::header::HeaderValue::from_static("DENY"),
            );

            // MIME sniffing oldini olish
            headers.insert(
                actix_web::http::header::HeaderName::from_static("x-content-type-options"),
                actix_web::http::header::HeaderValue::from_static("nosniff"),
            );

            // HSTS (faqat HTTPS da)
            if is_production {
                headers.insert(
                    actix_web::http::header::HeaderName::from_static("strict-transport-security"),
                    actix_web::http::header::HeaderValue::from_static(
                        "max-age=31536000; includeSubDomains; preload",
                    ),
                );
            }

            // Referrer Policy
            headers.insert(
                actix_web::http::header::HeaderName::from_static("referrer-policy"),
                actix_web::http::header::HeaderValue::from_static("strict-origin-when-cross-origin"),
            );

            // Permissions Policy — kamera/mikrofon/joylashuv o'chirish
            headers.insert(
                actix_web::http::header::HeaderName::from_static("permissions-policy"),
                actix_web::http::header::HeaderValue::from_static(
                    "camera=(), microphone=(), geolocation=(), interest-cohort=()",
                ),
            );

            // Legacy browser XSS filter
            headers.insert(
                actix_web::http::header::HeaderName::from_static("x-xss-protection"),
                actix_web::http::header::HeaderValue::from_static("1; mode=block"),
            );

            // Server headerini yashirish
            headers.insert(
                actix_web::http::header::HeaderName::from_static("x-powered-by"),
                actix_web::http::header::HeaderValue::from_static("Rust/Actix-Web"),
            );

            Ok(res)
        })
    }
}
