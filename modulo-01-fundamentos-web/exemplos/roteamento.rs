use actix_web::{
    web, App, HttpServer, HttpResponse, Result, 
    middleware, HttpRequest, HttpMessage
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Serialize)]
struct RespostaApi {
    endpoint: String,
    metodo: String,
    dados: serde_json::Value,
    timestamp: String,
}

#[derive(Debug, Deserialize)]
struct DadosUsuario {
    nome: String,
    email: String,
    idade: u32,
}

fn configurar_rotas_api(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api")
            .service(
                web::scope("/v1")
                    .route("/status", web::get().to(status_v1))
                    .route("/users", web::get().to(listar_usuarios_v1))
                    .route("/users", web::post().to(criar_usuario_v1))
            )
            .service(
                web::scope("/v2")
                    .route("/status", web::get().to(status_v2))
                    .route("/users", web::get().to(listar_usuarios_v2))
                    .route("/users", web::post().to(criar_usuario_v2))
            )
            .route("/health", web::get().to(health_check))
    );
}

async fn status_v1(req: HttpRequest) -> Result<HttpResponse> {
    let resposta = RespostaApi {
        endpoint: "/api/v1/status".to_string(),
        metodo: "GET".to_string(),
        dados: serde_json::json!({
            "versao": "1.0.0",
            "status": "ativo",
            "recursos": ["usuarios", "produtos"]
        }),
        timestamp: chrono::Utc::now().to_rfc3339(),
    };
    
    Ok(HttpResponse::Ok().json(resposta))
}

async fn status_v2(req: HttpRequest) -> Result<HttpResponse> {
    let resposta = RespostaApi {
        endpoint: "/api/v2/status".to_string(),
        metodo: "GET".to_string(),
        dados: serde_json::json!({
            "versao": "2.0.0",
            "status": "ativo",
            "recursos": ["usuarios", "produtos", "pedidos", "relatorios"],
            "melhorias": ["performance", "seguranca", "documentacao"]
        }),
        timestamp: chrono::Utc::now().to_rfc3339(),
    };
    
    Ok(HttpResponse::Ok().json(resposta))
}

async fn listar_usuarios_v1() -> Result<HttpResponse> {
    let usuarios = vec![
        serde_json::json!({
            "id": 1,
            "nome": "João Silva",
            "email": "joao@email.com"
        }),
        serde_json::json!({
            "id": 2,
            "nome": "Maria Santos",
            "email": "maria@email.com"
        })
    ];
    
    let resposta = RespostaApi {
        endpoint: "/api/v1/users".to_string(),
        metodo: "GET".to_string(),
        dados: serde_json::json!({
            "usuarios": usuarios,
            "total": 2
        }),
        timestamp: chrono::Utc::now().to_rfc3339(),
    };
    
    Ok(HttpResponse::Ok().json(resposta))
}

async fn listar_usuarios_v2() -> Result<HttpResponse> {
    let usuarios = vec![
        serde_json::json!({
            "id": "uuid-123",
            "nome": "João Silva",
            "email": "joao@email.com",
            "perfil": {
                "tipo": "premium",
                "ativo": true
            }
        }),
        serde_json::json!({
            "id": "uuid-456",
            "nome": "Maria Santos",
            "email": "maria@email.com",
            "perfil": {
                "tipo": "basico",
                "ativo": true
            }
        })
    ];
    
    let resposta = RespostaApi {
        endpoint: "/api/v2/users".to_string(),
        metodo: "GET".to_string(),
        dados: serde_json::json!({
            "usuarios": usuarios,
            "paginacao": {
                "total": 2,
                "pagina": 1,
                "limite": 10
            }
        }),
        timestamp: chrono::Utc::now().to_rfc3339(),
    };
    
    Ok(HttpResponse::Ok().json(resposta))
}

async fn criar_usuario_v1(dados: web::Json<DadosUsuario>) -> Result<HttpResponse> {
    let usuario = dados.into_inner();
    
    let resposta = RespostaApi {
        endpoint: "/api/v1/users".to_string(),
        metodo: "POST".to_string(),
        dados: serde_json::json!({
            "id": 999,
            "nome": usuario.nome,
            "email": usuario.email,
            "idade": usuario.idade,
            "criado_em": chrono::Utc::now().to_rfc3339()
        }),
        timestamp: chrono::Utc::now().to_rfc3339(),
    };
    
    Ok(HttpResponse::Created().json(resposta))
}

async fn criar_usuario_v2(dados: web::Json<DadosUsuario>) -> Result<HttpResponse> {
    let usuario = dados.into_inner();
    
    let resposta = RespostaApi {
        endpoint: "/api/v2/users".to_string(),
        metodo: "POST".to_string(),
        dados: serde_json::json!({
            "id": "uuid-789",
            "nome": usuario.nome,
            "email": usuario.email,
            "idade": usuario.idade,
            "perfil": {
                "tipo": "basico",
                "ativo": true,
                "criado_em": chrono::Utc::now().to_rfc3339()
            },
            "metadados": {
                "versao_api": "2.0.0",
                "cliente_ip": "127.0.0.1"
            }
        }),
        timestamp: chrono::Utc::now().to_rfc3339(),
    };
    
    Ok(HttpResponse::Created().json(resposta))
}

async fn health_check() -> Result<HttpResponse> {
    let resposta = RespostaApi {
        endpoint: "/api/health".to_string(),
        metodo: "GET".to_string(),
        dados: serde_json::json!({
            "status": "healthy",
            "uptime": std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            "memoria": {
                "usada_mb": 45.2,
                "total_mb": 1024.0
            },
            "conexoes_ativas": 1
        }),
        timestamp: chrono::Utc::now().to_rfc3339(),
    };
    
    Ok(HttpResponse::Ok().json(resposta))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("🚀 Servidor com Roteamento Avançado iniciando...");
    println!("📚 Endpoints disponíveis:");
    println!("  GET  /api/v1/status     - Status da API v1");
    println!("  GET  /api/v2/status     - Status da API v2");
    println!("  GET  /api/v1/users      - Listar usuários v1");
    println!("  GET  /api/v2/users      - Listar usuários v2");
    println!("  POST /api/v1/users      - Criar usuário v1");
    println!("  POST /api/v2/users      - Criar usuário v2");
    println!("  GET  /api/health        - Health check");
    println!("🌐 Acesse: http://localhost:8080");
    
    HttpServer::new(|| {
        App::new()
            .wrap(middleware::Logger::default())
            .wrap(middleware::DefaultHeaders::new()
                .header("X-API-Version", "1.0")
                .header("X-Powered-By", "Rust"))
            .configure(configurar_rotas_api)
            .default_service(web::route().to(|| async {
                HttpResponse::NotFound().json(serde_json::json!({
                    "erro": "Endpoint não encontrado",
                    "sugestao": "Verifique a documentação da API"
                }))
            }))
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}
