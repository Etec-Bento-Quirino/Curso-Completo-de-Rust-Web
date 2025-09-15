# 🔐 Módulo 6: Autenticação e Segurança

## 🎯 **Objetivos de Aprendizagem**

Ao final deste módulo, você será capaz de:
- ✅ Implementar autenticação JWT
- ✅ Gerenciar sessões seguras
- ✅ Hash de senhas com Argon2
- ✅ Configurar CORS e segurança HTTP
- ✅ Implementar rate limiting
- ✅ Proteger APIs com middleware

## 📚 **Conteúdo Teórico**

### **6.1 Autenticação JWT**

JSON Web Tokens são uma forma segura de autenticação stateless.

#### **Implementação Básica**
```rust
use jsonwebtoken::{encode, decode, Header, Algorithm, Validation, EncodingKey, DecodingKey};

#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    sub: String,
    exp: usize,
    iat: usize,
}

fn gerar_token(user_id: &str) -> Result<String, jsonwebtoken::errors::Error> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as usize;
    
    let claims = Claims {
        sub: user_id.to_owned(),
        exp: now + 3600, // 1 hora
        iat: now,
    };
    
    encode(&Header::default(), &claims, &EncodingKey::from_secret(JWT_SECRET.as_ref()))
}
```

### **6.2 Hash de Senhas**

#### **Argon2**
```rust
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use argon2::password_hash::{rand_core::OsRng, SaltString};

fn hash_password(password: &str) -> Result<String, argon2::password_hash::Error> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    
    let password_hash = argon2
        .hash_password(password.as_bytes(), &salt)?
        .to_string();
    
    Ok(password_hash)
}

fn verify_password(password: &str, hash: &str) -> bool {
    let parsed_hash = PasswordHash::new(hash).unwrap();
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed_hash)
        .is_ok()
}
```

### **6.3 Middleware de Autenticação**

```rust
use actix_web::{dev, middleware, FromRequest, HttpRequest};

pub struct AuthenticatedUser {
    pub user_id: String,
}

impl FromRequest for AuthenticatedUser {
    type Error = actix_web::Error;
    type Future = Pin<Box<dyn Future<Output = Result<Self, Self::Error>>>>;
    
    fn from_request(req: &HttpRequest, _payload: &mut dev::Payload) -> Self::Future {
        let auth_header = req.headers().get("Authorization");
        
        if let Some(header) = auth_header {
            if let Ok(header_str) = header.to_str() {
                if header_str.starts_with("Bearer ") {
                    let token = &header_str[7..];
                    if let Ok(claims) = verificar_token(token) {
                        return Box::pin(async move { Ok(AuthenticatedUser { user_id: claims.sub }) });
                    }
                }
            }
        }
        
        Box::pin(async move { Err(actix_web::error::ErrorUnauthorized("Token inválido")) })
    }
}
```

## 💻 **Exemplos Práticos**

### **Exemplo 1: Sistema de Login**
Ver arquivo: `exemplos/sistema_login.rs`

### **Exemplo 2: Middleware de Segurança**
Ver arquivo: `exemplos/middleware_seguranca.rs`

### **Exemplo 3: Rate Limiting**
Ver arquivo: `exemplos/rate_limiting.rs`

## 🛠️ **Projeto Prático: API Segura**

### **Objetivo**
Criar uma API completamente segura com autenticação robusta.

### **Funcionalidades**
- ✅ Registro e login de usuários
- ✅ Autenticação JWT
- ✅ Autorização baseada em roles
- ✅ Rate limiting
- ✅ Logs de segurança
- ✅ Proteção contra ataques comuns

## 🎯 **Atividades Práticas**

### **Atividade 1: Sistema de Permissões**
Implemente um sistema de permissões granulares.

### **Atividade 2: 2FA**
Adicione autenticação de dois fatores.

### **Atividade 3: OAuth2**
Integre login com Google/GitHub.

---

**Próximo Módulo**: [Módulo 7: Aplicações Desktop com Tauri](../modulo-07-desktop-tauri/README.md)

---

**Desenvolvido com ❤️ para a comunidade Rust brasileira**

*ETEC Bento Quirino - Curso Completo de Rust para Desenvolvimento Web*
