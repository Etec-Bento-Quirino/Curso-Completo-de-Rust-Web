# 🗄️ Módulo 5: Bancos de Dados

## 🎯 **Objetivos de Aprendizagem**

Ao final deste módulo, você será capaz de:
- ✅ Integrar bancos de dados com Rust
- ✅ Trabalhar com Diesel ORM
- ✅ Implementar migrations
- ✅ Executar queries complexas
- ✅ Gerenciar conexões e pools
- ✅ Implementar cache com Redis

## 📚 **Conteúdo Teórico**

### **5.1 Diesel ORM**

Diesel é o ORM mais popular para Rust, oferecendo type safety e performance.

#### **Configuração Básica**
```toml
[dependencies]
diesel = { version = "2.1", features = ["postgres", "chrono"] }
dotenv = "0.15"
```

#### **Schema Definition**
```rust
use diesel::prelude::*;

#[derive(Queryable, Selectable)]
#[diesel(table_name = users)]
pub struct User {
    pub id: i32,
    pub name: String,
    pub email: String,
    pub created_at: chrono::NaiveDateTime,
}

#[derive(Insertable)]
#[diesel(table_name = users)]
pub struct NewUser {
    pub name: String,
    pub email: String,
}
```

### **5.2 SQLx**

SQLx é uma alternativa assíncrona ao Diesel.

#### **Queries Assíncronas**
```rust
use sqlx::PgPool;

async fn get_users(pool: &PgPool) -> Result<Vec<User>, sqlx::Error> {
    let users = sqlx::query_as!(
        User,
        "SELECT id, name, email, created_at FROM users"
    )
    .fetch_all(pool)
    .await?;
    
    Ok(users)
}
```

## 💻 **Exemplos Práticos**

### **Exemplo 1: CRUD com Diesel**
Ver arquivo: `exemplos/diesel_crud.rs`

### **Exemplo 2: Queries Complexas**
Ver arquivo: `exemplos/queries_complexas.rs`

### **Exemplo 3: Migrations**
Ver arquivo: `exemplos/migrations.rs`

## 🛠️ **Projeto Prático: Sistema de E-commerce**

### **Objetivo**
Criar um sistema completo de e-commerce com persistência de dados.

### **Funcionalidades**
- ✅ CRUD de produtos
- ✅ Sistema de pedidos
- ✅ Gerenciamento de estoque
- ✅ Relatórios e analytics
- ✅ Cache com Redis

## 🎯 **Atividades Práticas**

### **Atividade 1: Blog com Comentários**
Implemente um sistema de blog com comentários aninhados.

### **Atividade 2: Sistema de Reservas**
Crie um sistema de reservas para hotel/restaurante.

### **Atividade 3: Analytics Dashboard**
Desenvolva um dashboard com dados em tempo real.

---

**Próximo Módulo**: [Módulo 6: Autenticação e Segurança](../modulo-06-autenticacao/README.md)

---

**Desenvolvido com ❤️ para a comunidade Rust brasileira**

*ETEC Bento Quirino - Curso Completo de Rust para Desenvolvimento Web*
