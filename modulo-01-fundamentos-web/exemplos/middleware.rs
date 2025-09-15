use actix_web::{
    dev::{forward_ready, Service, ServiceRequest, ServiceResponse, Transform},
    Error, HttpMessage, middleware, web, App, HttpServer, HttpResponse, Result,
};
use futures_util::future::LocalBoxFuture;
use std::{
    future::{ready, Ready},
    rc::Rc,
    sync::atomic::{AtomicU64, Ordering},
    time::Instant,
};

static REQUEST_COUNT: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone)]
pub struct TimingMiddleware;

impl<S, B> Transform<S, ServiceRequest> for TimingMiddleware
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type InitError = ();
    type Transform = TimingMiddlewareService<S>;
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(TimingMiddlewareService {
            service: Rc::new(service),
        }))
    }
}

pub struct TimingMiddlewareService<S> {
    service: Rc<S>,
}

impl<S, B> Service<ServiceRequest> for TimingMiddlewareService<S>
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
        let service = self.service.clone();
        let start_time = Instant::now();
        let method = req.method().clone();
        let path = req.path().to_string();
        let request_id = REQUEST_COUNT.fetch_add(1, Ordering::SeqCst) + 1;

        println!(
            "🚀 [Request #{}] {} {} - Iniciado",
            request_id,
            method,
            path
        );

        Box::pin(async move {
            let res = service.call(req).await?;
            let duration = start_time.elapsed();
            
            println!(
                "✅ [Request #{}] {} {} - Concluído em {:?}",
                request_id,
                method,
                path,
                duration
            );

            Ok(res)
        })
    }
}

#[derive(Debug, Clone)]
pub struct AuthMiddleware;

impl<S, B> Transform<S, ServiceRequest> for AuthMiddleware
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type InitError = ();
    type Transform = AuthMiddlewareService<S>;
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(AuthMiddlewareService {
            service: Rc::new(service),
        }))
    }
}

pub struct AuthMiddlewareService<S> {
    service: Rc<S>,
}

impl<S, B> Service<ServiceRequest> for AuthMiddlewareService<S>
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
        let service = self.service.clone();
        let path = req.path().to_string();

        // Verificar se o endpoint requer autenticação
        if path.starts_with("/api/protected/") {
            if let Some(auth_header) = req.headers().get("Authorization") {
                if let Ok(auth_str) = auth_header.to_str() {
                    if auth_str.starts_with("Bearer ") {
                        let token = &auth_str[7..];
                        
                        // Verificação simples do token (em produção, usar JWT)
                        if token == "token-secreto-123" {
                            println!("🔐 Autenticação válida para: {}", path);
                            
                            // Adicionar informações do usuário ao request
                            req.extensions_mut().insert("user_id".to_string(), "12345".to_string());
                            
                            Box::pin(async move {
                                let res = service.call(req).await?;
                                Ok(res)
                            })
                        } else {
                            println!("❌ Token inválido para: {}", path);
                            Box::pin(async move {
                                Ok(ServiceResponse::new(
                                    req.into_parts().0,
                                    HttpResponse::Unauthorized().json(serde_json::json!({
                                        "erro": "Token de autenticação inválido"
                                    }))
                                ))
                            })
                        }
                    } else {
                        println!("❌ Formato de token inválido para: {}", path);
                        Box::pin(async move {
                            Ok(ServiceResponse::new(
                                req.into_parts().0,
                                HttpResponse::Unauthorized().json(serde_json::json!({
                                    "erro": "Formato de token inválido. Use 'Bearer <token>'"
                                }))
                            ))
                        })
                    }
                } else {
                    println!("❌ Header de autorização inválido para: {}", path);
                    Box::pin(async move {
                        Ok(ServiceResponse::new(
                            req.into_parts().0,
                            HttpResponse::Unauthorized().json(serde_json::json!({
                                "erro": "Header de autorização inválido"
                            }))
                        ))
                    })
                }
            } else {
                println!("❌ Token de autorização ausente para: {}", path);
                Box::pin(async move {
                    Ok(ServiceResponse::new(
                        req.into_parts().0,
                        HttpResponse::Unauthorized().json(serde_json::json!({
                            "erro": "Token de autorização ausente"
                        }))
                    ))
                })
            }
        } else {
            // Endpoint público, não requer autenticação
            Box::pin(async move {
                let res = service.call(req).await?;
                Ok(res)
            })
        }
    }
}

async fn endpoint_publico() -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "mensagem": "Este é um endpoint público",
        "acesso": "livre"
    })))
}

async fn endpoint_protegido(req: actix_web::HttpRequest) -> Result<HttpResponse> {
    // Recuperar informações do usuário do middleware
    if let Some(user_id) = req.extensions().get::<String>() {
        Ok(HttpResponse::Ok().json(serde_json::json!({
            "mensagem": "Este é um endpoint protegido",
            "usuario_id": user_id,
            "acesso": "autenticado"
        })))
    } else {
        Ok(HttpResponse::InternalServerError().json(serde_json::json!({
            "erro": "Erro interno do servidor"
        })))
    }
}

async fn info_middleware(req: actix_web::HttpRequest) -> Result<HttpResponse> {
    let headers: Vec<(String, String)> = req
        .headers()
        .iter()
        .map(|(name, value)| {
            (
                name.to_string(),
                value.to_str().unwrap_or("").to_string(),
            )
        })
        .collect();

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "request_info": {
            "method": req.method().to_string(),
            "path": req.path(),
            "query": req.query_string(),
            "headers": headers,
            "request_count": REQUEST_COUNT.load(Ordering::SeqCst)
        }
    })))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("🚀 Servidor com Middleware Personalizado iniciando...");
    println!("📚 Endpoints disponíveis:");
    println!("  GET  /publico           - Endpoint público (sem autenticação)");
    println!("  GET  /api/protected/   - Endpoint protegido (requer Bearer token)");
    println!("  GET  /info             - Informações da requisição");
    println!("🔑 Token de exemplo: 'token-secreto-123'");
    println!("🌐 Acesse: http://localhost:8080");
    
    HttpServer::new(|| {
        App::new()
            .wrap(TimingMiddleware)
            .wrap(AuthMiddleware)
            .wrap(middleware::Logger::default())
            .wrap(middleware::DefaultHeaders::new()
                .header("X-Powered-By", "Rust-Middleware")
                .header("X-Custom-Header", "Middleware-Example"))
            .route("/publico", web::get().to(endpoint_publico))
            .route("/api/protected/dados", web::get().to(endpoint_protegido))
            .route("/info", web::get().to(info_middleware))
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}
