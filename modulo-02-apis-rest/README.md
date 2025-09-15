# 🔧 Módulo 2: APIs REST com Actix Web

**[⬅️ Anterior: Módulo 1 - Fundamentos Web](../modulo-01-fundamentos-web/README.md)** | **[🏠 Índice Principal](../README.md)** | **[➡️ Próximo: Módulo 3 - Frontend Yew](../modulo-03-frontend-yew/README.md)**

---

## 🎯 **Objetivos de Aprendizagem**

Ao final deste módulo, você será capaz de:
- ✅ Construir APIs REST completas com Actix Web
- ✅ Implementar operações CRUD (Create, Read, Update, Delete)
- ✅ Trabalhar com serialização JSON (Serde)
- ✅ Implementar validação de dados
- ✅ Gerenciar estados da aplicação
- ✅ Tratar erros de forma elegante

## 📚 **Conteúdo Teórico**

### **2.1 Framework Actix Web**

Actix Web é o framework web mais popular do Rust, conhecido por sua performance e ergonomia.

#### **Características Principais**
- **⚡ Alto Desempenho**: Um dos frameworks mais rápidos
- **🛡️ Type Safety**: Segurança de tipos em tempo de compilação
- **🔄 Async/Await**: Suporte nativo para programação assíncrona
- **📦 Middleware**: Sistema extensível de middleware
- **🔧 Extensível**: Fácil de personalizar e estender

#### **Estrutura de um Handler**
```rust
use actix_web::{web, HttpResponse, Result};

async fn meu_handler(
    dados: web::Json<MeuModelo>,
    path: web::Path<String>,
    query: web::Query<MeuQuery>,
) -> Result<HttpResponse> {
    // Lógica do handler
    Ok(HttpResponse::Ok().json("Resposta"))
}
```

### **2.2 Serialização com Serde**

Serde é a biblioteca padrão para serialização/deserialização em Rust.

#### **Derives Essenciais**
```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Usuario {
    id: u32,
    nome: String,
    email: String,
    ativo: bool,
}
```

#### **Validação com Validator**
```rust
use validator::{Validate, ValidationError};

#[derive(Debug, Validate, Deserialize)]
struct CriarUsuario {
    #[validate(length(min = 2, max = 50))]
    nome: String,
    
    #[validate(email)]
    email: String,
    
    #[validate(range(min = 18, max = 120))]
    idade: u32,
}
```

### **2.3 Padrões de API REST**

#### **Convenções de Endpoints**
```
GET    /api/users          - Listar usuários
GET    /api/users/{id}     - Buscar usuário específico
POST   /api/users          - Criar novo usuário
PUT    /api/users/{id}     - Atualizar usuário completo
PATCH  /api/users/{id}     - Atualizar usuário parcial
DELETE /api/users/{id}     - Deletar usuário
```

#### **Códigos de Status HTTP**
```rust
use actix_web::http::StatusCode;

// Sucesso
HttpResponse::Ok()                    // 200
HttpResponse::Created()               // 201
HttpResponse::NoContent()             // 204

// Erro do cliente
HttpResponse::BadRequest()            // 400
HttpResponse::Unauthorized()          // 401
HttpResponse::Forbidden()             // 403
HttpResponse::NotFound()              // 404

// Erro do servidor
HttpResponse::InternalServerError()   // 500
```

### **2.4 Gerenciamento de Estado**

#### **App State com Arc<Mutex<T>>**
```rust
use std::sync::{Arc, Mutex};
use std::collections::HashMap;

type AppState = Arc<Mutex<HashMap<String, Usuario>>>;

async fn criar_usuario(
    dados: web::Json<CriarUsuario>,
    state: web::Data<AppState>,
) -> Result<HttpResponse> {
    let mut db = state.lock().unwrap();
    // Operações com o banco em memória
}
```

#### **Estado Compartilhado**
```rust
#[derive(Clone)]
struct AppState {
    db: Arc<Mutex<HashMap<String, Usuario>>>,
    config: Arc<Config>,
    cache: Arc<Mutex<HashMap<String, String>>>,
}
```

### **2.5 Tratamento de Erros**

#### **Erros Customizados**
```rust
use actix_web::{error, HttpResponse, Result};

#[derive(Debug, thiserror::Error)]
enum ApiError {
    #[error("Usuário não encontrado: {id}")]
    UsuarioNaoEncontrado { id: String },
    
    #[error("Email já existe: {email}")]
    EmailJaExiste { email: String },
    
    #[error("Erro de validação: {erro}")]
    ValidacaoErro { erro: String },
}

impl error::ResponseError for ApiError {
    fn error_response(&self) -> HttpResponse {
        match self {
            ApiError::UsuarioNaoEncontrado { .. } => {
                HttpResponse::NotFound().json(serde_json::json!({
                    "erro": self.to_string()
                }))
            }
            ApiError::EmailJaExiste { .. } => {
                HttpResponse::Conflict().json(serde_json::json!({
                    "erro": self.to_string()
                }))
            }
            ApiError::ValidacaoErro { .. } => {
                HttpResponse::BadRequest().json(serde_json::json!({
                    "erro": self.to_string()
                }))
            }
        }
    }
}
```

## 💻 **Exemplos Práticos**

### **Exemplo 1: API de Usuários Completa**
Ver arquivo: `exemplos/api_usuarios.rs`

### **Exemplo 2: API de Produtos com Validação**
Ver arquivo: `exemplos/api_produtos.rs`

### **Exemplo 3: API com Paginação**
Ver arquivo: `exemplos/api_paginacao.rs`

### **Exemplo 4: API com Cache**
Ver arquivo: `exemplos/api_cache.rs`

## 🛠️ **Projeto Prático: Sistema de Blog**

### **Objetivo**
Criar um sistema completo de blog com APIs REST.

### **Funcionalidades**
- ✅ CRUD de posts
- ✅ CRUD de comentários
- ✅ CRUD de usuários
- ✅ Sistema de tags
- ✅ Busca e filtros
- ✅ Validação de dados
- ✅ Tratamento de erros

### **Estrutura do Projeto**
```
sistema-blog/
├── Cargo.toml
├── src/
│   ├── main.rs
│   ├── models/
│   │   ├── mod.rs
│   │   ├── usuario.rs
│   │   ├── post.rs
│   │   └── comentario.rs
│   ├── handlers/
│   │   ├── mod.rs
│   │   ├── usuarios.rs
│   │   ├── posts.rs
│   │   └── comentarios.rs
│   ├── errors.rs
│   ├── state.rs
│   └── utils.rs
```

### **Implementação**

#### **Cargo.toml**
```toml
[package]
name = "sistema-blog"
version = "0.1.0"
edition = "2021"

[dependencies]
actix-web = "4.4"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
validator = { version = "0.16", features = ["derive"] }
uuid = { version = "1.6", features = ["v4", "serde"] }
chrono = { version = "0.4", features = ["serde"] }
thiserror = "1.0"
anyhow = "1.0"
```

#### **Models** (`src/models/usuario.rs`)
```rust
use serde::{Deserialize, Serialize};
use validator::Validate;
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Usuario {
    pub id: String,
    pub nome: String,
    pub email: String,
    pub bio: Option<String>,
    pub ativo: bool,
    pub criado_em: DateTime<Utc>,
    pub atualizado_em: DateTime<Utc>,
}

#[derive(Debug, Validate, Deserialize)]
pub struct CriarUsuario {
    #[validate(length(min = 2, max = 100))]
    pub nome: String,
    
    #[validate(email)]
    pub email: String,
    
    #[validate(length(max = 500))]
    pub bio: Option<String>,
}

#[derive(Debug, Validate, Deserialize)]
pub struct AtualizarUsuario {
    #[validate(length(min = 2, max = 100))]
    pub nome: Option<String>,
    
    #[validate(length(max = 500))]
    pub bio: Option<String>,
}

impl Usuario {
    pub fn new(dados: CriarUsuario) -> Self {
        let agora = Utc::now();
        
        Self {
            id: Uuid::new_v4().to_string(),
            nome: dados.nome,
            email: dados.email,
            bio: dados.bio,
            ativo: true,
            criado_em: agora,
            atualizado_em: agora,
        }
    }
    
    pub fn atualizar(&mut self, dados: AtualizarUsuario) {
        if let Some(nome) = dados.nome {
            self.nome = nome;
        }
        if let Some(bio) = dados.bio {
            self.bio = Some(bio);
        }
        self.atualizado_em = Utc::now();
    }
}
```

#### **Models** (`src/models/post.rs`)
```rust
use serde::{Deserialize, Serialize};
use validator::Validate;
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Post {
    pub id: String,
    pub titulo: String,
    pub conteudo: String,
    pub autor_id: String,
    pub tags: Vec<String>,
    pub publicado: bool,
    pub visualizacoes: u32,
    pub criado_em: DateTime<Utc>,
    pub atualizado_em: DateTime<Utc>,
    pub publicado_em: Option<DateTime<Utc>>,
}

#[derive(Debug, Validate, Deserialize)]
pub struct CriarPost {
    #[validate(length(min = 5, max = 200))]
    pub titulo: String,
    
    #[validate(length(min = 50, max = 10000))]
    pub conteudo: String,
    
    pub tags: Vec<String>,
}

#[derive(Debug, Validate, Deserialize)]
pub struct AtualizarPost {
    #[validate(length(min = 5, max = 200))]
    pub titulo: Option<String>,
    
    #[validate(length(min = 50, max = 10000))]
    pub conteudo: Option<String>,
    
    pub tags: Option<Vec<String>>,
    pub publicado: Option<bool>,
}

impl Post {
    pub fn new(dados: CriarPost, autor_id: String) -> Self {
        let agora = Utc::now();
        
        Self {
            id: Uuid::new_v4().to_string(),
            titulo: dados.titulo,
            conteudo: dados.conteudo,
            autor_id,
            tags: dados.tags,
            publicado: false,
            visualizacoes: 0,
            criado_em: agora,
            atualizado_em: agora,
            publicado_em: None,
        }
    }
    
    pub fn atualizar(&mut self, dados: AtualizarPost) {
        if let Some(titulo) = dados.titulo {
            self.titulo = titulo;
        }
        if let Some(conteudo) = dados.conteudo {
            self.conteudo = conteudo;
        }
        if let Some(tags) = dados.tags {
            self.tags = tags;
        }
        if let Some(publicado) = dados.publicado {
            self.publicado = publicado;
            if publicado && self.publicado_em.is_none() {
                self.publicado_em = Some(Utc::now());
            }
        }
        self.atualizado_em = Utc::now();
    }
    
    pub fn incrementar_visualizacoes(&mut self) {
        self.visualizacoes += 1;
    }
}
```

#### **Handlers** (`src/handlers/usuarios.rs`)
```rust
use crate::models::usuario::{Usuario, CriarUsuario, AtualizarUsuario};
use crate::errors::ApiError;
use crate::state::AppState;
use actix_web::{web, HttpResponse, Result};
use validator::Validate;

pub async fn criar_usuario(
    dados: web::Json<CriarUsuario>,
    state: web::Data<AppState>,
) -> Result<HttpResponse> {
    // Validar dados
    dados.validate()
        .map_err(|e| ApiError::ValidacaoErro { 
            erro: e.to_string() 
        })?;
    
    let mut db = state.db.lock().unwrap();
    
    // Verificar se email já existe
    if db.values().any(|u| u.email == dados.email) {
        return Err(ApiError::EmailJaExiste { 
            email: dados.email.clone() 
        }.into());
    }
    
    let usuario = Usuario::new(dados.into_inner());
    let id = usuario.id.clone();
    db.insert(id.clone(), usuario);
    
    Ok(HttpResponse::Created().json(serde_json::json!({
        "id": id,
        "mensagem": "Usuário criado com sucesso"
    })))
}

pub async fn listar_usuarios(
    query: web::Query<UsuarioQuery>,
    state: web::Data<AppState>,
) -> Result<HttpResponse> {
    let db = state.db.lock().unwrap();
    let mut usuarios: Vec<&Usuario> = db.values().collect();
    
    // Aplicar filtros
    if let Some(ativo) = query.ativo {
        usuarios.retain(|u| u.ativo == ativo);
    }
    
    if let Some(busca) = &query.busca {
        usuarios.retain(|u| 
            u.nome.to_lowercase().contains(&busca.to_lowercase()) ||
            u.email.to_lowercase().contains(&busca.to_lowercase())
        );
    }
    
    // Aplicar paginação
    let total = usuarios.len();
    let offset = query.offset.unwrap_or(0);
    let limit = query.limit.unwrap_or(10);
    
    usuarios.sort_by(|a, b| b.criado_em.cmp(&a.criado_em));
    usuarios = usuarios.into_iter()
        .skip(offset)
        .take(limit)
        .collect();
    
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "usuarios": usuarios,
        "paginacao": {
            "total": total,
            "offset": offset,
            "limit": limit,
            "tem_proxima": offset + limit < total
        }
    })))
}

pub async fn buscar_usuario(
    path: web::Path<String>,
    state: web::Data<AppState>,
) -> Result<HttpResponse> {
    let db = state.db.lock().unwrap();
    let id = path.into_inner();
    
    match db.get(&id) {
        Some(usuario) => Ok(HttpResponse::Ok().json(usuario)),
        None => Err(ApiError::UsuarioNaoEncontrado { id }.into()),
    }
}

pub async fn atualizar_usuario(
    path: web::Path<String>,
    dados: web::Json<AtualizarUsuario>,
    state: web::Data<AppState>,
) -> Result<HttpResponse> {
    // Validar dados
    dados.validate()
        .map_err(|e| ApiError::ValidacaoErro { 
            erro: e.to_string() 
        })?;
    
    let mut db = state.db.lock().unwrap();
    let id = path.into_inner();
    
    match db.get_mut(&id) {
        Some(usuario) => {
            usuario.atualizar(dados.into_inner());
            Ok(HttpResponse::Ok().json(usuario))
        }
        None => Err(ApiError::UsuarioNaoEncontrado { id }.into()),
    }
}

pub async fn deletar_usuario(
    path: web::Path<String>,
    state: web::Data<AppState>,
) -> Result<HttpResponse> {
    let mut db = state.db.lock().unwrap();
    let id = path.into_inner();
    
    match db.remove(&id) {
        Some(_) => Ok(HttpResponse::Ok().json(serde_json::json!({
            "mensagem": "Usuário deletado com sucesso"
        }))),
        None => Err(ApiError::UsuarioNaoEncontrado { id }.into()),
    }
}

#[derive(Debug, serde::Deserialize)]
pub struct UsuarioQuery {
    pub ativo: Option<bool>,
    pub busca: Option<String>,
    pub offset: Option<usize>,
    pub limit: Option<usize>,
}
```

#### **Main** (`src/main.rs`)
```rust
use actix_web::{web, App, HttpServer, middleware};
use std::collections::HashMap;
use std::sync::Mutex;

mod models;
mod handlers;
mod errors;
mod state;
mod utils;

use handlers::usuarios::*;
use state::AppState;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("🚀 Sistema de Blog iniciando...");
    println!("📚 Endpoints disponíveis:");
    println!("  GET    /api/usuarios      - Listar usuários");
    println!("  POST   /api/usuarios      - Criar usuário");
    println!("  GET    /api/usuarios/{{id}} - Buscar usuário");
    println!("  PUT    /api/usuarios/{{id}} - Atualizar usuário");
    println!("  DELETE /api/usuarios/{{id}} - Deletar usuário");
    println!("🌐 Acesse: http://localhost:8080");
    
    let app_state = AppState::new();
    
    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(app_state.clone()))
            .wrap(middleware::Logger::default())
            .wrap(middleware::Cors::default()
                .allowed_origin("http://localhost:3000")
                .allowed_methods(vec!["GET", "POST", "PUT", "DELETE"])
                .allowed_headers(vec![
                    actix_web::http::header::AUTHORIZATION,
                    actix_web::http::header::ACCEPT,
                    actix_web::http::header::CONTENT_TYPE,
                ])
                .supports_credentials())
            .service(
                web::scope("/api")
                    .service(
                        web::scope("/usuarios")
                            .route("", web::get().to(listar_usuarios))
                            .route("", web::post().to(criar_usuario))
                            .route("/{id}", web::get().to(buscar_usuario))
                            .route("/{id}", web::put().to(atualizar_usuario))
                            .route("/{id}", web::delete().to(deletar_usuario))
                    )
            )
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}
```

## 🎯 **Atividades Práticas**

### **Atividade 1: API de E-commerce**
Crie uma API para um sistema de e-commerce com:
- Produtos (nome, preço, descrição, categoria)
- Categorias (nome, descrição)
- Pedidos (cliente, produtos, total, status)

### **Atividade 2: API de Biblioteca**
Implemente uma API para sistema de biblioteca:
- Livros (título, autor, ISBN, disponível)
- Usuários (nome, email, tipo)
- Empréstimos (livro, usuário, data, devolução)

### **Atividade 3: API de Agendamento**
Desenvolva uma API para sistema de agendamento:
- Serviços (nome, duração, preço)
- Profissionais (nome, especialidade, disponibilidade)
- Agendamentos (serviço, profissional, cliente, horário)

## 📝 **Exercícios de Fixação**

### **Exercício 1**
Implemente validação customizada para CPF em um modelo de usuário.

### **Exercício 2**
Crie um middleware que rate limiting (limite de requisições por IP).

### **Exercício 3**
Implemente cache com TTL para endpoints de leitura.

## 🔗 **Recursos Adicionais**

- [Actix Web Documentation](https://actix.rs/docs/)
- [Serde Documentation](https://serde.rs/)
- [Validator Documentation](https://docs.rs/validator/)
- [REST API Design](https://restfulapi.net/)

---

## 🧭 **Navegação do Curso**

**[⬅️ Anterior: Módulo 1 - Fundamentos Web](../modulo-01-fundamentos-web/README.md)** | **[🏠 Índice Principal](../README.md)** | **[➡️ Próximo: Módulo 3 - Frontend Yew](../modulo-03-frontend-yew/README.md)**

---

**Desenvolvido com ❤️ para a comunidade Rust brasileira**

*ETEC Bento Quirino - Curso Completo de Rust para Desenvolvimento Web*
