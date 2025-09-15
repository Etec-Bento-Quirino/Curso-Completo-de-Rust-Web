# 🎯 Módulo 10: Projeto Full-Stack Completo

## 🎯 **Objetivos de Aprendizagem**

Ao final deste módulo, você será capaz de:
- ✅ Integrar todos os conceitos aprendidos
- ✅ Arquitetar uma aplicação completa
- ✅ Implementar frontend e backend
- ✅ Fazer deploy em produção
- ✅ Monitorar e manter a aplicação
- ✅ Documentar e versionar o projeto

## 📚 **Projeto: E-commerce Completo**

### **Visão Geral**

Vamos criar um sistema completo de e-commerce que integra todos os conceitos aprendidos nos módulos anteriores:

- **Backend**: API REST com Actix Web
- **Frontend**: Interface moderna com Yew
- **Banco de Dados**: PostgreSQL com Diesel
- **Autenticação**: JWT com segurança robusta
- **Deploy**: Docker + Cloud Provider
- **Monitoramento**: Logs e métricas
- **Testes**: Suite completa de testes

### **Funcionalidades Principais**

#### **Para Clientes**
- ✅ Catálogo de produtos
- ✅ Carrinho de compras
- ✅ Sistema de pedidos
- ✅ Histórico de compras
- ✅ Avaliações e comentários
- ✅ Wishlist

#### **Para Administradores**
- ✅ Dashboard administrativo
- ✅ Gerenciamento de produtos
- ✅ Controle de estoque
- ✅ Relatórios de vendas
- ✅ Gerenciamento de usuários
- ✅ Configurações do sistema

#### **Técnicas**
- ✅ Busca e filtros avançados
- ✅ Recomendações personalizadas
- ✅ Notificações em tempo real
- ✅ Sistema de cupons
- ✅ Integração com pagamentos
- ✅ API para mobile

## 🏗️ **Arquitetura do Sistema**

### **Backend (Rust + Actix Web)**

```
backend/
├── src/
│   ├── main.rs
│   ├── config/
│   │   ├── mod.rs
│   │   └── database.rs
│   ├── models/
│   │   ├── mod.rs
│   │   ├── user.rs
│   │   ├── product.rs
│   │   ├── order.rs
│   │   └── review.rs
│   ├── handlers/
│   │   ├── mod.rs
│   │   ├── auth.rs
│   │   ├── products.rs
│   │   ├── orders.rs
│   │   └── admin.rs
│   ├── middleware/
│   │   ├── mod.rs
│   │   ├── auth.rs
│   │   └── cors.rs
│   ├── services/
│   │   ├── mod.rs
│   │   ├── email.rs
│   │   └── payment.rs
│   ├── utils/
│   │   ├── mod.rs
│   │   ├── jwt.rs
│   │   └── validation.rs
│   └── errors.rs
├── migrations/
├── tests/
├── Dockerfile
├── docker-compose.yml
└── Cargo.toml
```

### **Frontend (Yew + WASM)**

```
frontend/
├── src/
│   ├── main.rs
│   ├── components/
│   │   ├── mod.rs
│   │   ├── header.rs
│   │   ├── product_card.rs
│   │   ├── cart.rs
│   │   └── admin_panel.rs
│   ├── pages/
│   │   ├── mod.rs
│   │   ├── home.rs
│   │   ├── product_list.rs
│   │   ├── product_detail.rs
│   │   ├── cart.rs
│   │   ├── checkout.rs
│   │   └── admin.rs
│   ├── services/
│   │   ├── mod.rs
│   │   ├── api.rs
│   │   └── auth.rs
│   ├── hooks/
│   │   ├── mod.rs
│   │   ├── use_auth.rs
│   │   └── use_cart.rs
│   ├── types.rs
│   └── router.rs
├── static/
│   ├── index.html
│   ├── styles.css
│   └── images/
├── tests/
├── index.html
└── Cargo.toml
```

### **Mobile App (Tauri)**

```
mobile/
├── src-tauri/
│   ├── src/
│   │   ├── main.rs
│   │   ├── commands/
│   │   │   ├── mod.rs
│   │   │   ├── products.rs
│   │   │   └── orders.rs
│   │   └── lib.rs
│   ├── Cargo.toml
│   └── tauri.conf.json
├── src/
│   ├── main.js
│   ├── components/
│   └── pages/
└── package.json
```

## 💻 **Implementação Passo a Passo**

### **Fase 1: Setup e Configuração**

1. **Configurar banco de dados**
```sql
-- migrations/001_initial.sql
CREATE TABLE users (
    id SERIAL PRIMARY KEY,
    email VARCHAR(255) UNIQUE NOT NULL,
    password_hash VARCHAR(255) NOT NULL,
    name VARCHAR(255) NOT NULL,
    role VARCHAR(50) DEFAULT 'user',
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE products (
    id SERIAL PRIMARY KEY,
    name VARCHAR(255) NOT NULL,
    description TEXT,
    price DECIMAL(10,2) NOT NULL,
    stock INTEGER DEFAULT 0,
    category VARCHAR(100),
    image_url VARCHAR(500),
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE orders (
    id SERIAL PRIMARY KEY,
    user_id INTEGER REFERENCES users(id),
    total DECIMAL(10,2) NOT NULL,
    status VARCHAR(50) DEFAULT 'pending',
    shipping_address TEXT NOT NULL,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE order_items (
    id SERIAL PRIMARY KEY,
    order_id INTEGER REFERENCES orders(id),
    product_id INTEGER REFERENCES products(id),
    quantity INTEGER NOT NULL,
    price DECIMAL(10,2) NOT NULL
);
```

2. **Configurar dependências**
```toml
# backend/Cargo.toml
[package]
name = "ecommerce-backend"
version = "0.1.0"
edition = "2021"

[dependencies]
actix-web = "4.4"
actix-cors = "0.6"
diesel = { version = "2.1", features = ["postgres", "chrono"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
jsonwebtoken = "9.2"
argon2 = "0.5"
uuid = { version = "1.6", features = ["v4", "serde"] }
chrono = { version = "0.4", features = ["serde"] }
tokio = { version = "1.35", features = ["full"] }
anyhow = "1.0"
thiserror = "1.0"
tracing = "0.1"
tracing-subscriber = "0.3"
dotenvy = "0.15"

[dev-dependencies]
actix-web-test = "4.2"
sqlx-test = "0.7"
```

### **Fase 2: Backend Core**

1. **Models**
```rust
// backend/src/models/user.rs
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

#[derive(Queryable, Selectable, Serialize, Clone)]
#[diesel(table_name = crate::schema::users)]
pub struct User {
    pub id: i32,
    pub email: String,
    pub password_hash: String,
    pub name: String,
    pub role: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Insertable, Deserialize)]
#[diesel(table_name = crate::schema::users)]
pub struct NewUser {
    pub email: String,
    pub password_hash: String,
    pub name: String,
    pub role: String,
}

#[derive(Deserialize)]
pub struct CreateUser {
    pub email: String,
    pub password: String,
    pub name: String,
}

#[derive(Deserialize)]
pub struct LoginUser {
    pub email: String,
    pub password: String,
}
```

2. **Handlers**
```rust
// backend/src/handlers/auth.rs
use actix_web::{web, HttpResponse, Result};
use crate::models::user::{CreateUser, LoginUser};
use crate::services::auth_service::AuthService;
use crate::utils::jwt::generate_token;

pub async fn register(
    user_data: web::Json<CreateUser>,
    auth_service: web::Data<AuthService>,
) -> Result<HttpResponse> {
    match auth_service.register_user(user_data.into_inner()).await {
        Ok(user) => {
            let token = generate_token(user.id)?;
            Ok(HttpResponse::Created().json(serde_json::json!({
                "user": user,
                "token": token
            })))
        }
        Err(e) => Ok(HttpResponse::BadRequest().json(serde_json::json!({
            "error": e.to_string()
        })))
    }
}

pub async fn login(
    login_data: web::Json<LoginUser>,
    auth_service: web::Data<AuthService>,
) -> Result<HttpResponse> {
    match auth_service.authenticate_user(login_data.into_inner()).await {
        Ok(user) => {
            let token = generate_token(user.id)?;
            Ok(HttpResponse::Ok().json(serde_json::json!({
                "user": user,
                "token": token
            })))
        }
        Err(e) => Ok(HttpResponse::Unauthorized().json(serde_json::json!({
            "error": e.to_string()
        })))
    }
}
```

### **Fase 3: Frontend**

1. **Componente Principal**
```rust
// frontend/src/main.rs
use yew::prelude::*;
use yew_router::prelude::*;
use crate::router::{switch, Route};
use crate::hooks::use_auth::AuthProvider;

#[function_component]
fn App() -> Html {
    html! {
        <BrowserRouter>
            <AuthProvider>
                <div class="app">
                    <Header />
                    <main class="main-content">
                        <Switch<Route> render={switch} />
                    </main>
                    <Footer />
                </div>
            </AuthProvider>
        </BrowserRouter>
    }
}

#[wasm_bindgen(start)]
pub fn main() {
    wasm_logger::init(wasm_logger::Config::default());
    yew::Renderer::<App>::new().render();
}
```

2. **Página de Produtos**
```rust
// frontend/src/pages/product_list.rs
use yew::prelude::*;
use crate::components::product_card::ProductCard;
use crate::services::api::ApiService;
use crate::types::Product;

#[function_component]
pub fn ProductList() -> Html {
    let products = use_state(|| Vec::<Product>::new());
    let loading = use_state(|| true);
    let error = use_state(|| None);
    
    {
        let products = products.clone();
        let loading = loading.clone();
        let error = error.clone();
        
        use_effect(move || {
            let products = products.clone();
            let loading = loading.clone();
            let error = error.clone();
            
            wasm_bindgen_futures::spawn_local(async move {
                match ApiService::get_products().await {
                    Ok(data) => {
                        products.set(data);
                        loading.set(false);
                    }
                    Err(e) => {
                        error.set(Some(e));
                        loading.set(false);
                    }
                }
            });
        });
    }
    
    html! {
        <div class="product-list">
            <h1>{"Produtos"}</h1>
            
            if *loading {
                <div class="loading">{"Carregando..."}</div>
            } else if let Some(err) = &*error {
                <div class="error">{format!("Erro: {}", err)}</div>
            } else {
                <div class="products-grid">
                    {for (*products).iter().map(|product| {
                        html! {
                            <ProductCard product={product.clone()} />
                        }
                    })}
                </div>
            }
        </div>
    }
}
```

### **Fase 4: Deploy e Monitoramento**

1. **Docker Compose**
```yaml
# docker-compose.yml
version: '3.8'

services:
  postgres:
    image: postgres:15
    environment:
      POSTGRES_DB: ecommerce
      POSTGRES_USER: postgres
      POSTGRES_PASSWORD: password
    volumes:
      - postgres_data:/var/lib/postgresql/data
    ports:
      - "5432:5432"

  redis:
    image: redis:7-alpine
    ports:
      - "6379:6379"

  backend:
    build: ./backend
    ports:
      - "8080:8080"
    environment:
      - DATABASE_URL=postgres://postgres:password@postgres:5432/ecommerce
      - REDIS_URL=redis://redis:6379
      - JWT_SECRET=your-secret-key
    depends_on:
      - postgres
      - redis

  frontend:
    build: ./frontend
    ports:
      - "3000:3000"
    depends_on:
      - backend

volumes:
  postgres_data:
```

2. **GitHub Actions**
```yaml
# .github/workflows/deploy.yml
name: Deploy to Production

on:
  push:
    branches: [ main ]

jobs:
  deploy:
    runs-on: ubuntu-latest
    
    steps:
    - uses: actions/checkout@v4
    
    - name: Deploy to production
      run: |
        echo "Deploying to production..."
        # Comandos de deploy aqui
```

## 🎯 **Entregáveis do Projeto**

### **Código**
- ✅ Backend completo com todas as APIs
- ✅ Frontend responsivo e interativo
- ✅ Mobile app com Tauri
- ✅ Testes unitários e de integração
- ✅ Documentação completa

### **Deploy**
- ✅ Aplicação rodando em produção
- ✅ CI/CD configurado
- ✅ Monitoramento ativo
- ✅ Backup automatizado

### **Documentação**
- ✅ README detalhado
- ✅ API documentation
- ✅ Guia de instalação
- ✅ Contributing guidelines

## 🏆 **Critérios de Avaliação**

### **Funcionalidade (40%)**
- Todas as funcionalidades implementadas
- Integração entre componentes
- Tratamento de erros
- Validação de dados

### **Qualidade de Código (30%)**
- Estrutura e organização
- Testes abrangentes
- Documentação
- Boas práticas do Rust

### **Deploy e Operação (20%)**
- Deploy em produção
- Monitoramento
- Logs estruturados
- CI/CD funcionando

### **Inovação e Extras (10%)**
- Funcionalidades extras
- Otimizações de performance
- UX/UI diferenciada
- Integrações avançadas

## 🚀 **Próximos Passos**

Após completar o projeto:

1. **Compartilhe** seu projeto no GitHub
2. **Escreva** um artigo sobre sua experiência
3. **Contribua** com a comunidade Rust
4. **Busque** oportunidades profissionais
5. **Continue** aprendendo e evoluindo

---

**Parabéns! Você completou o Curso Completo de Rust para Desenvolvimento Web!** 🎉

---

**Desenvolvido com ❤️ para a comunidade Rust brasileira**

*ETEC Bento Quirino - Curso Completo de Rust para Desenvolvimento Web*
