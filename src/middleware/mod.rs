use actix_cors::Cors;
use actix_web::http::header;

pub fn configure_cors(frontend_url: &str) -> Cors {
    if frontend_url == "*" || frontend_url.is_empty() {
        Cors::permissive()
    } else {
        let mut cors = Cors::default()
            .allowed_methods(vec!["GET", "POST", "PUT", "DELETE", "PATCH", "OPTIONS"])
            .allowed_headers(vec![
                header::AUTHORIZATION,
                header::ACCEPT,
                header::CONTENT_TYPE,
            ])
            .supports_credentials()
            .max_age(3600);

        let origins: Vec<&str> = frontend_url.split(',').map(|s| s.trim().trim_end_matches('/')).collect();
        for origin in origins {
            if !origin.is_empty() {
                cors = cors.allowed_origin(origin);
            }
        }
        cors
    }
}
