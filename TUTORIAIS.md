# 📚 Tutoriais Passo a Passo - Curso Completo de Rust para Desenvolvimento Web

## 🎯 **Guia de Tutoriais Práticos**

Este documento contém tutoriais detalhados para cada módulo do curso, com exemplos práticos e projetos completos.

---

## 📋 **Índice de Tutoriais**

### **Módulo 1: 🏗️ Fundamentos Web em Rust**
- [Tutorial 1.1: Primeiro Servidor HTTP](#tutorial-11-primeiro-servidor-http)
- [Tutorial 1.2: Roteamento Básico](#tutorial-12-roteamento-básico)
- [Tutorial 1.3: Middleware e Headers](#tutorial-13-middleware-e-headers)

### **Módulo 2: 🔧 APIs REST com Actix Web**
- [Tutorial 2.1: API REST Básica](#tutorial-21-api-rest-básica)
- [Tutorial 2.2: CRUD Completo](#tutorial-22-crud-completo)
- [Tutorial 2.3: Validação e Erros](#tutorial-23-validação-e-erros)

### **Módulo 3: 🎨 Frontend com Yew**
- [Tutorial 3.1: Primeiro Componente](#tutorial-31-primeiro-componente)
- [Tutorial 3.2: Estado e Props](#tutorial-32-estado-e-props)
- [Tutorial 3.3: Comunicação com API](#tutorial-33-comunicação-com-api)

### **Módulo 4: ⚡ WebAssembly (WASM)**
- [Tutorial 4.1: Compilando para WASM](#tutorial-41-compilando-para-wasm)
- [Tutorial 4.2: Integração JavaScript](#tutorial-42-integração-javascript)
- [Tutorial 4.3: Performance WASM](#tutorial-43-performance-wasm)

### **Módulo 5: 🗄️ Bancos de Dados**
- [Tutorial 5.1: Configuração Diesel](#tutorial-51-configuração-diesel)
- [Tutorial 5.2: Migrations e Schema](#tutorial-52-migrations-e-schema)
- [Tutorial 5.3: Queries Avançadas](#tutorial-53-queries-avançadas)

### **Módulo 6: 🔐 Autenticação e Segurança**
- [Tutorial 6.1: JWT Authentication](#tutorial-61-jwt-authentication)
- [Tutorial 6.2: Hash de Senhas](#tutorial-62-hash-de-senhas)
- [Tutorial 6.3: CORS e Segurança](#tutorial-63-cors-e-segurança)

### **Módulo 7: 📱 Aplicações Desktop com Tauri**
- [Tutorial 7.1: Primeira App Tauri](#tutorial-71-primeira-app-tauri)
- [Tutorial 7.2: APIs Nativas](#tutorial-72-apis-nativas)
- [Tutorial 7.3: Distribuição](#tutorial-73-distribuição)

### **Módulo 8: 🚀 Deploy e Performance**
- [Tutorial 8.1: Docker](#tutorial-81-docker)
- [Tutorial 8.2: Deploy Cloud](#tutorial-82-deploy-cloud)
- [Tutorial 8.3: Monitoramento](#tutorial-83-monitoramento)

### **Módulo 9: 🧪 Testes e CI/CD**
- [Tutorial 9.1: Testes Unitários](#tutorial-91-testes-unitários)
- [Tutorial 9.2: Testes de Integração](#tutorial-92-testes-de-integração)
- [Tutorial 9.3: GitHub Actions](#tutorial-93-github-actions)

### **Módulo 10: 🎯 Projeto Full-Stack**
- [Tutorial 10.1: Arquitetura](#tutorial-101-arquitetura)
- [Tutorial 10.2: Implementação](#tutorial-102-implementação)
- [Tutorial 10.3: Deploy Final](#tutorial-103-deploy-final)

---

## 📖 **Tutoriais Detalhados**

### **Tutorial 1.1: Primeiro Servidor HTTP**

**Objetivo**: Criar um servidor HTTP básico em Rust

**Passos**:

1. **Criar novo projeto**:
```bash
cargo new primeiro-servidor
cd primeiro-servidor
```

2. **Adicionar dependências** (`Cargo.toml`):
```toml
[dependencies]
actix-web = "4.4"
tokio = { version = "1.35", features = ["full"] }
```

3. **Código principal** (`src/main.rs`):
```rust
use actix_web::{web, App, HttpResponse, HttpServer, Result};

async fn hello() -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json("Olá, mundo! 🌐"))
}

async fn info() -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "nome": "Primeiro Servidor Rust",
        "versao": "1.0.0",
        "status": "online"
    })))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("🚀 Servidor iniciando em http://localhost:8080");
    
    HttpServer::new(|| {
        App::new()
            .route("/", web::get().to(hello))
            .route("/info", web::get().to(info))
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}
```

4. **Executar**:
```bash
cargo run
```

5. **Testar**:
```bash
curl http://localhost:8080
curl http://localhost:8080/info
```

**Resultado**: Servidor HTTP funcional respondendo JSON

---

### **Tutorial 2.1: API REST Básica**

**Objetivo**: Criar uma API REST com CRUD básico

**Passos**:

1. **Estrutura do projeto**:
```
api-rest/
├── Cargo.toml
├── src/
│   ├── main.rs
│   ├── models.rs
│   └── handlers.rs
```

2. **Dependências** (`Cargo.toml`):
```toml
[dependencies]
actix-web = "4.4"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
uuid = { version = "1.6", features = ["v4", "serde"] }
tokio = { version = "1.35", features = ["full"] }
```

3. **Modelos** (`src/models.rs`):
```rust
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: String,
    pub nome: String,
    pub email: String,
    pub idade: u32,
}

#[derive(Debug, Deserialize)]
pub struct CreateUser {
    pub nome: String,
    pub email: String,
    pub idade: u32,
}

#[derive(Debug, Deserialize)]
pub struct UpdateUser {
    pub nome: Option<String>,
    pub email: Option<String>,
    pub idade: Option<u32>,
}

impl User {
    pub fn new(dados: CreateUser) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            nome: dados.nome,
            email: dados.email,
            idade: dados.idade,
        }
    }
}
```

4. **Handlers** (`src/handlers.rs`):
```rust
use crate::models::{User, CreateUser, UpdateUser};
use actix_web::{web, HttpResponse, Result};
use std::collections::HashMap;
use std::sync::Mutex;

pub type UserDb = Mutex<HashMap<String, User>>;

pub async fn criar_usuario(
    dados: web::Json<CreateUser>,
    db: web::Data<UserDb>,
) -> Result<HttpResponse> {
    let usuario = User::new(dados.into_inner());
    let id = usuario.id.clone();
    
    let mut users = db.lock().unwrap();
    users.insert(id.clone(), usuario);
    
    Ok(HttpResponse::Created().json(serde_json::json!({
        "message": "Usuário criado com sucesso",
        "id": id
    })))
}

pub async fn listar_usuarios(db: web::Data<UserDb>) -> Result<HttpResponse> {
    let users = db.lock().unwrap();
    let usuarios: Vec<User> = users.values().cloned().collect();
    
    Ok(HttpResponse::Ok().json(usuarios))
}

pub async fn buscar_usuario(
    path: web::Path<String>,
    db: web::Data<UserDb>,
) -> Result<HttpResponse> {
    let users = db.lock().unwrap();
    let id = path.into_inner();
    
    match users.get(&id) {
        Some(user) => Ok(HttpResponse::Ok().json(user)),
        None => Ok(HttpResponse::NotFound().json(serde_json::json!({
            "error": "Usuário não encontrado"
        }))),
    }
}

pub async fn atualizar_usuario(
    path: web::Path<String>,
    dados: web::Json<UpdateUser>,
    db: web::Data<UserDb>,
) -> Result<HttpResponse> {
    let mut users = db.lock().unwrap();
    let id = path.into_inner();
    
    match users.get_mut(&id) {
        Some(user) => {
            let dados = dados.into_inner();
            
            if let Some(nome) = dados.nome {
                user.nome = nome;
            }
            if let Some(email) = dados.email {
                user.email = email;
            }
            if let Some(idade) = dados.idade {
                user.idade = idade;
            }
            
            Ok(HttpResponse::Ok().json(user))
        }
        None => Ok(HttpResponse::NotFound().json(serde_json::json!({
            "error": "Usuário não encontrado"
        }))),
    }
}

pub async fn deletar_usuario(
    path: web::Path<String>,
    db: web::Data<UserDb>,
) -> Result<HttpResponse> {
    let mut users = db.lock().unwrap();
    let id = path.into_inner();
    
    match users.remove(&id) {
        Some(_) => Ok(HttpResponse::Ok().json(serde_json::json!({
            "message": "Usuário deletado com sucesso"
        }))),
        None => Ok(HttpResponse::NotFound().json(serde_json::json!({
            "error": "Usuário não encontrado"
        }))),
    }
}
```

5. **Main** (`src/main.rs`):
```rust
use actix_web::{web, App, HttpServer};
use handlers::{criar_usuario, listar_usuarios, buscar_usuario, atualizar_usuario, deletar_usuario, UserDb};
use std::collections::HashMap;
use std::sync::Mutex;

mod models;
mod handlers;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let db = web::Data::new(UserDb::new(HashMap::new()));
    
    println!("🚀 API REST iniciando em http://localhost:8080");
    println!("📚 Endpoints disponíveis:");
    println!("  GET    /api/users");
    println!("  POST   /api/users");
    println!("  GET    /api/users/{{id}}");
    println!("  PUT    /api/users/{{id}}");
    println!("  DELETE /api/users/{{id}}");
    
    HttpServer::new(move || {
        App::new()
            .app_data(db.clone())
            .service(
                web::scope("/api")
                    .route("/users", web::get().to(listar_usuarios))
                    .route("/users", web::post().to(criar_usuario))
                    .route("/users/{id}", web::get().to(buscar_usuario))
                    .route("/users/{id}", web::put().to(atualizar_usuario))
                    .route("/users/{id}", web::delete().to(deletar_usuario))
            )
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}
```

**Teste da API**:
```bash
# Criar usuário
curl -X POST http://localhost:8080/api/users \
  -H "Content-Type: application/json" \
  -d '{"nome":"João Silva","email":"joao@email.com","idade":30}'

# Listar usuários
curl http://localhost:8080/api/users

# Buscar usuário
curl http://localhost:8080/api/users/{id}

# Atualizar usuário
curl -X PUT http://localhost:8080/api/users/{id} \
  -H "Content-Type: application/json" \
  -d '{"nome":"João Santos"}'

# Deletar usuário
curl -X DELETE http://localhost:8080/api/users/{id}
```

---

### **Tutorial 3.1: Primeiro Componente Yew**

**Objetivo**: Criar um componente frontend básico com Yew

**Passos**:

1. **Configurar projeto WASM**:
```bash
cargo new --lib yew-frontend
cd yew-frontend
```

2. **Dependências** (`Cargo.toml`):
```toml
[lib]
crate-type = ["cdylib"]

[dependencies]
yew = "0.21"
wasm-bindgen = "0.2"

[dependencies.web-sys]
version = "0.3"
features = [
  "console",
  "Document",
  "Element",
  "HtmlElement",
  "Window",
]
```

3. **Componente básico** (`src/lib.rs`):
```rust
use yew::prelude::*;

#[function_component]
fn App() -> Html {
    html! {
        <div class="container">
            <h1>{"🌐 Frontend Rust com Yew"}</h1>
            <Counter />
            <UserForm />
        </div>
    }
}

#[function_component]
fn Counter() -> Html {
    let count = use_state(|| 0);
    
    let increment = {
        let count = count.clone();
        Callback::from(move |_| {
            count.set(*count + 1);
        })
    };
    
    let decrement = {
        let count = count.clone();
        Callback::from(move |_| {
            count.set(*count - 1);
        })
    };
    
    html! {
        <div class="counter">
            <h2>{"Contador: "}{*count}</h2>
            <button onclick={increment}>{"➕"}</button>
            <button onclick={decrement}>{"➖"}</button>
        </div>
    }
}

#[function_component]
fn UserForm() -> Html {
    let name = use_state(|| String::new());
    let email = use_state(|| String::new());
    
    let on_name_change = {
        let name = name.clone();
        Callback::from(move |e: Event| {
            let target = e.target_dyn_into::<web_sys::HtmlInputElement>();
            if let Some(input) = target {
                name.set(input.value());
            }
        })
    };
    
    let on_email_change = {
        let email = email.clone();
        Callback::from(move |e: Event| {
            let target = e.target_dyn_into::<web_sys::HtmlInputElement>();
            if let Some(input) = target {
                email.set(input.value());
            }
        })
    };
    
    let on_submit = {
        let name = name.clone();
        let email = email.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            let nome = (*name).clone();
            let email_val = (*email).clone();
            
            if !nome.is_empty() && !email_val.is_empty() {
                web_sys::console::log_1(&format!("Usuário: {} - {}", nome, email_val).into());
                name.set(String::new());
                email.set(String::new());
            }
        })
    };
    
    html! {
        <form onsubmit={on_submit} class="user-form">
            <h2>{"📝 Formulário de Usuário"}</h2>
            <div>
                <label>{"Nome:"}</label>
                <input 
                    type="text" 
                    value={(*name).clone()}
                    onchange={on_name_change}
                    placeholder="Digite seu nome"
                />
            </div>
            <div>
                <label>{"Email:"}</label>
                <input 
                    type="email" 
                    value={(*email).clone()}
                    onchange={on_email_change}
                    placeholder="Digite seu email"
                />
            </div>
            <button type="submit">{"Enviar"}</button>
        </form>
    }
}

#[wasm_bindgen(start)]
pub fn main() {
    wasm_logger::init(wasm_logger::Config::default());
    yew::Renderer::<App>::new().render();
}
```

4. **HTML template** (`index.html`):
```html
<!DOCTYPE html>
<html>
<head>
    <meta charset="utf-8">
    <title>Yew Frontend</title>
    <style>
        body {
            font-family: Arial, sans-serif;
            max-width: 800px;
            margin: 0 auto;
            padding: 20px;
        }
        .container {
            text-align: center;
        }
        .counter {
            margin: 20px 0;
            padding: 20px;
            border: 2px solid #007acc;
            border-radius: 10px;
        }
        .counter button {
            margin: 0 10px;
            padding: 10px 20px;
            font-size: 18px;
            border: none;
            border-radius: 5px;
            cursor: pointer;
        }
        .user-form {
            margin: 20px 0;
            padding: 20px;
            border: 2px solid #28a745;
            border-radius: 10px;
            text-align: left;
        }
        .user-form div {
            margin: 10px 0;
        }
        .user-form label {
            display: block;
            margin-bottom: 5px;
            font-weight: bold;
        }
        .user-form input {
            width: 100%;
            padding: 8px;
            border: 1px solid #ddd;
            border-radius: 4px;
        }
        .user-form button {
            background: #28a745;
            color: white;
            padding: 10px 20px;
            border: none;
            border-radius: 4px;
            cursor: pointer;
        }
    </style>
</head>
<body>
    <div id="app"></div>
    <script type="module">
        import init from './pkg/yew_frontend.js';
        init();
    </script>
</body>
</html>
```

5. **Build e serve**:
```bash
# Instalar wasm-pack se não tiver
cargo install wasm-pack

# Build
wasm-pack build --target web --out-dir pkg

# Servir (usando Python)
python -m http.server 8000
```

**Resultado**: Frontend interativo com componentes Yew funcionando no navegador

---

## 🎯 **Próximos Passos**

1. **Complete os tutoriais** de cada módulo
2. **Implemente os projetos** práticos
3. **Experimente** com suas próprias variações
4. **Compartilhe** seus resultados na comunidade

---

**Desenvolvido com ❤️ para a comunidade Rust brasileira**

*ETEC Bento Quirino - Curso Completo de Rust para Desenvolvimento Web*
