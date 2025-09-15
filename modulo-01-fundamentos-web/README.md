# 🏗️ Módulo 1: Fundamentos Web em Rust

**[🏠 Voltar ao Índice Principal](../README.md)** | **[➡️ Próximo: Módulo 2 - APIs REST](../modulo-02-apis-rest/README.md)**

---

## 🎯 **Objetivos de Aprendizagem**

Ao final deste módulo, você será capaz de:
- ✅ Entender os conceitos fundamentais de desenvolvimento web com Rust
- ✅ Criar servidores HTTP básicos
- ✅ Implementar roteamento simples
- ✅ Trabalhar com middleware e headers
- ✅ Compreender o modelo assíncrono do Rust para web

## 📚 **Conteúdo Teórico**

### **1.1 Introdução ao Desenvolvimento Web com Rust**

Rust está revolucionando o desenvolvimento web com suas características únicas:

#### **Vantagens do Rust para Web**
- **🛡️ Segurança de Memória**: Zero segfaults, zero vazamentos
- **⚡ Performance**: Velocidade comparável a C/C++
- **🔒 Thread Safety**: Concorrência segura por design
- **📦 WebAssembly**: Compilação nativa para WASM
- **🌱 Ecossistema**: Frameworks maduros e ativos

#### **Frameworks Web Principais**
```rust
// Actix Web - Framework mais popular
actix-web = "4.4"

// Rocket - Framework com sintaxe expressiva
rocket = "0.5"

// Axum - Framework modular do Tokio
axum = "0.7"

// Warp - Framework funcional
warp = "0.3"
```

### **1.2 Modelo Assíncrono em Rust**

Rust usa um modelo assíncrono baseado em `async/await`:

```rust
use tokio::time::{sleep, Duration};

async fn operacao_lenta() -> String {
    sleep(Duration::from_secs(2)).await;
    "Operação concluída!".to_string()
}

#[tokio::main]
async fn main() {
    let resultado = operacao_lenta().await;
    println!("{}", resultado);
}
```

#### **Conceitos Importantes**
- **Future**: Representa um valor que estará disponível no futuro
- **Async**: Marca funções que podem ser pausadas
- **Await**: Pausa a execução até o Future ser resolvido
- **Executor**: Runtime que executa as Futures

### **1.3 HTTP e Conceitos Fundamentais**

#### **Estrutura de uma Requisição HTTP**
```http
GET /api/users HTTP/1.1
Host: localhost:8080
Content-Type: application/json
Authorization: Bearer token123

{
  "nome": "João Silva",
  "email": "joao@email.com"
}
```

#### **Estrutura de uma Resposta HTTP**
```http
HTTP/1.1 200 OK
Content-Type: application/json
Content-Length: 45

{
  "id": "123",
  "nome": "João Silva",
  "email": "joao@email.com"
}
```

### **1.4 Roteamento e Middleware**

#### **Roteamento Básico**
```rust
use actix_web::{web, App, HttpServer, HttpResponse};

async fn hello() -> HttpResponse {
    HttpResponse::Ok().json("Olá, mundo!")
}

fn configurar_rotas(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api")
            .route("/hello", web::get().to(hello))
            .route("/users", web::get().to(listar_usuarios))
            .route("/users", web::post().to(criar_usuario))
    );
}
```

#### **Middleware**
```rust
use actix_web::{middleware, App, HttpServer};

App::new()
    .wrap(middleware::Logger::default())
    .wrap(middleware::Compress::default())
    .wrap(middleware::Cors::default())
```

## 💻 **Exemplos Práticos**

### **Exemplo 1: Servidor HTTP Básico**
Ver arquivo: `exemplos/servidor_basico.rs`

### **Exemplo 2: Roteamento Avançado**
Ver arquivo: `exemplos/roteamento.rs`

### **Exemplo 3: Middleware Personalizado**
Ver arquivo: `exemplos/middleware.rs`

### **Exemplo 4: Headers e CORS**
Ver arquivo: `exemplos/headers_cors.rs`

## 🛠️ **Projeto Prático: Servidor de Status**

### **Objetivo**
Criar um servidor que fornece informações de status do sistema.

### **Funcionalidades**
- ✅ Endpoint `/health` - Status de saúde
- ✅ Endpoint `/info` - Informações do sistema
- ✅ Endpoint `/metrics` - Métricas básicas
- ✅ Middleware de logging
- ✅ Headers de segurança

### **Estrutura do Projeto**
```
servidor-status/
├── Cargo.toml
├── src/
│   ├── main.rs
│   ├── handlers.rs
│   ├── middleware.rs
│   └── models.rs
```

### **Implementação**

#### **Cargo.toml**
```toml
[package]
name = "servidor-status"
version = "0.1.0"
edition = "2021"

[dependencies]
actix-web = "4.4"
tokio = { version = "1.35", features = ["full"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
chrono = { version = "0.4", features = ["serde"] }
```

#### **Models** (`src/models.rs`)
```rust
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

#[derive(Debug, Serialize)]
pub struct HealthStatus {
    pub status: String,
    pub timestamp: DateTime<Utc>,
    pub uptime: u64,
    pub version: String,
}

#[derive(Debug, Serialize)]
pub struct SystemInfo {
    pub name: String,
    pub version: String,
    pub environment: String,
    pub rust_version: String,
}

#[derive(Debug, Serialize)]
pub struct Metrics {
    pub requests_total: u64,
    pub active_connections: u32,
    pub memory_usage: f64,
    pub cpu_usage: f64,
}
```

#### **Handlers** (`src/handlers.rs`)
```rust
use crate::models::{HealthStatus, SystemInfo, Metrics};
use actix_web::{HttpResponse, Result};
use chrono::Utc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

static REQUEST_COUNT: AtomicU64 = AtomicU64::new(0);

pub async fn health() -> Result<HttpResponse> {
    let status = HealthStatus {
        status: "healthy".to_string(),
        timestamp: Utc::now(),
        uptime: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    };
    
    Ok(HttpResponse::Ok().json(status))
}

pub async fn info() -> Result<HttpResponse> {
    let info = SystemInfo {
        name: "Servidor de Status Rust".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        environment: std::env::var("ENVIRONMENT").unwrap_or_else(|_| "development".to_string()),
        rust_version: env!("RUSTC_SEMVER").to_string(),
    };
    
    Ok(HttpResponse::Ok().json(info))
}

pub async fn metrics() -> Result<HttpResponse> {
    let count = REQUEST_COUNT.fetch_add(1, Ordering::SeqCst);
    
    let metrics = Metrics {
        requests_total: count + 1,
        active_connections: 1,
        memory_usage: get_memory_usage(),
        cpu_usage: get_cpu_usage(),
    };
    
    Ok(HttpResponse::Ok().json(metrics))
}

fn get_memory_usage() -> f64 {
    // Implementação simplificada
    45.2
}

fn get_cpu_usage() -> f64 {
    // Implementação simplificada
    12.8
}
```

#### **Middleware** (`src/middleware.rs`)
```rust
use actix_web::{
    dev::{forward_ready, Service, ServiceRequest, ServiceResponse, Transform},
    Error, HttpMessage,
};
use futures_util::future::LocalBoxFuture;
use std::{
    future::{ready, Ready},
    rc::Rc,
};

pub struct LoggingMiddleware;

impl<S, B> Transform<S, ServiceRequest> for LoggingMiddleware
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type InitError = ();
    type Transform = LoggingMiddlewareService<S>;
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(LoggingMiddlewareService {
            service: Rc::new(service),
        }))
    }
}

pub struct LoggingMiddlewareService<S> {
    service: Rc<S>,
}

impl<S, B> Service<ServiceRequest> for LoggingMiddlewareService<S>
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
        let method = req.method().clone();
        let path = req.path().to_string();
        let timestamp = chrono::Utc::now();

        Box::pin(async move {
            println!(
                "🌐 [{}] {} {}",
                timestamp.format("%Y-%m-%d %H:%M:%S"),
                method,
                path
            );

            let res = service.call(req).await?;
            Ok(res)
        })
    }
}
```

#### **Main** (`src/main.rs`)
```rust
use actix_web::{web, App, HttpServer, middleware};
use handlers::{health, info, metrics};
use middleware::LoggingMiddleware;

mod models;
mod handlers;
mod middleware;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("🚀 Servidor de Status iniciando...");
    println!("📊 Endpoints disponíveis:");
    println!("  GET /health  - Status de saúde");
    println!("  GET /info    - Informações do sistema");
    println!("  GET /metrics - Métricas do sistema");
    println!("🌐 Acesse: http://localhost:8080");

    HttpServer::new(|| {
        App::new()
            .wrap(LoggingMiddleware)
            .wrap(middleware::DefaultHeaders::new().header("X-Content-Type-Options", "nosniff"))
            .wrap(middleware::Cors::default()
                .allowed_origin("http://localhost:3000")
                .allowed_methods(vec!["GET", "POST"])
                .allowed_headers(vec![actix_web::http::header::AUTHORIZATION, actix_web::http::header::ACCEPT])
                .supports_credentials())
            .route("/health", web::get().to(health))
            .route("/info", web::get().to(info))
            .route("/metrics", web::get().to(metrics))
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}
```

## 🎯 **Atividades Práticas**

### **Atividade 1: Servidor de Echo**
Crie um servidor que retorna exatamente o que recebe:
- Endpoint `POST /echo` que retorna o body da requisição
- Endpoint `GET /echo/{message}` que retorna a mensagem da URL

### **Atividade 2: Servidor de Arquivos**
Implemente um servidor que serve arquivos estáticos:
- Endpoint `GET /files/{filename}` para servir arquivos
- Middleware para log de acessos
- Headers de cache apropriados

### **Atividade 3: API de Cálculos**
Crie uma API para operações matemáticas:
- Endpoint `POST /calculate` com operação e números
- Validação de entrada
- Tratamento de erros (divisão por zero, etc.)

## 📝 **Exercícios de Fixação**

### **Exercício 1**
Explique a diferença entre `async` e `await` em Rust.

### **Exercício 2**
Implemente um middleware que conta o número de requisições por IP.

### **Exercício 3**
Crie um endpoint que retorna informações sobre o sistema operacional.

## 🔗 **Recursos Adicionais**

- [Documentação Actix Web](https://actix.rs/docs/)
- [Async Book](https://rust-lang.github.io/async-book/)
- [Tokio Tutorial](https://tokio.rs/tokio/tutorial)
- [HTTP Status Codes](https://developer.mozilla.org/en-US/docs/Web/HTTP/Status)

---

## 🧭 **Navegação do Curso**

**[🏠 Voltar ao Índice Principal](../README.md)** | **[➡️ Próximo: Módulo 2 - APIs REST](../modulo-02-apis-rest/README.md)**

---

**Desenvolvido com ❤️ para a comunidade Rust brasileira**

*ETEC Bento Quirino - Curso Completo de Rust para Desenvolvimento Web*
