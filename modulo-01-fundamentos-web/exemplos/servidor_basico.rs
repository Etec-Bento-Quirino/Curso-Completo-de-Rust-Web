use actix_web::{web, App, HttpResponse, HttpServer, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Mutex;

#[derive(Debug, Serialize)]
struct MensagemResposta {
    mensagem: String,
    timestamp: String,
    status: String,
}

#[derive(Debug, Deserialize)]
struct MensagemRequisicao {
    nome: String,
    idade: u32,
}

async fn hello() -> Result<HttpResponse> {
    let resposta = MensagemResposta {
        mensagem: "Olá, mundo! 🌐".to_string(),
        timestamp: chrono::Utc::now().to_rfc3339(),
        status: "sucesso".to_string(),
    };
    
    Ok(HttpResponse::Ok().json(resposta))
}

async fn info() -> Result<HttpResponse> {
    let mut info = HashMap::new();
    info.insert("nome", "Servidor Rust Básico");
    info.insert("versao", env!("CARGO_PKG_VERSION"));
    info.insert("rust_version", env!("RUSTC_SEMVER"));
    info.insert("ambiente", "desenvolvimento");
    
    Ok(HttpResponse::Ok().json(info))
}

async fn saudacao(dados: web::Json<MensagemRequisicao>) -> Result<HttpResponse> {
    let nome = &dados.nome;
    let idade = dados.idade;
    
    let mensagem = if idade >= 18 {
        format!("Olá {}, você é maior de idade! 🎉", nome)
    } else {
        format!("Olá {}, você é menor de idade! 👶", nome)
    };
    
    let resposta = MensagemResposta {
        mensagem,
        timestamp: chrono::Utc::now().to_rfc3339(),
        status: "sucesso".to_string(),
    };
    
    Ok(HttpResponse::Ok().json(resposta))
}

async fn calcular(path: web::Path<(i32, i32)>) -> Result<HttpResponse> {
    let (a, b) = path.into_inner();
    
    let mut resultados = HashMap::new();
    resultados.insert("soma", a + b);
    resultados.insert("subtracao", a - b);
    resultados.insert("multiplicacao", a * b);
    
    if b != 0 {
        resultados.insert("divisao", a as f64 / b as f64);
    } else {
        resultados.insert("divisao", "erro: divisão por zero".to_string());
    }
    
    Ok(HttpResponse::Ok().json(resultados))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("🚀 Servidor HTTP Básico iniciando...");
    println!("📚 Endpoints disponíveis:");
    println!("  GET  /              - Mensagem de boas-vindas");
    println!("  GET  /info          - Informações do servidor");
    println!("  POST /saudacao      - Saudação personalizada");
    println!("  GET  /calcular/{a}/{b} - Operações matemáticas");
    println!("🌐 Acesse: http://localhost:8080");
    
    HttpServer::new(|| {
        App::new()
            .route("/", web::get().to(hello))
            .route("/info", web::get().to(info))
            .route("/saudacao", web::post().to(saudacao))
            .route("/calcular/{a}/{b}", web::get().to(calcular))
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}
