use actix_web::{web, App, HttpServer, HttpResponse, Result, middleware};
use serde::{Deserialize, Serialize};
use validator::Validate;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

type UserDb = Arc<Mutex<HashMap<String, Usuario>>>;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Usuario {
    id: String,
    nome: String,
    email: String,
    idade: u32,
    ativo: bool,
    criado_em: DateTime<Utc>,
    atualizado_em: DateTime<Utc>,
}

#[derive(Debug, Validate, Deserialize)]
struct CriarUsuario {
    #[validate(length(min = 2, max = 100))]
    nome: String,
    
    #[validate(email)]
    email: String,
    
    #[validate(range(min = 18, max = 120))]
    idade: u32,
}

#[derive(Debug, Validate, Deserialize)]
struct AtualizarUsuario {
    #[validate(length(min = 2, max = 100))]
    nome: Option<String>,
    
    #[validate(range(min = 18, max = 120))]
    idade: Option<u32>,
    
    ativo: Option<bool>,
}

#[derive(Debug, Deserialize)]
struct UsuarioQuery {
    ativo: Option<bool>,
    busca: Option<String>,
    offset: Option<usize>,
    limit: Option<usize>,
}

impl Usuario {
    fn new(dados: CriarUsuario) -> Self {
        let agora = Utc::now();
        
        Self {
            id: Uuid::new_v4().to_string(),
            nome: dados.nome,
            email: dados.email,
            idade: dados.idade,
            ativo: true,
            criado_em: agora,
            atualizado_em: agora,
        }
    }
    
    fn atualizar(&mut self, dados: AtualizarUsuario) {
        if let Some(nome) = dados.nome {
            self.nome = nome;
        }
        if let Some(idade) = dados.idade {
            self.idade = idade;
        }
        if let Some(ativo) = dados.ativo {
            self.ativo = ativo;
        }
        self.atualizado_em = Utc::now();
    }
}

async fn criar_usuario(
    dados: web::Json<CriarUsuario>,
    db: web::Data<UserDb>,
) -> Result<HttpResponse> {
    // Validar dados de entrada
    if let Err(erros) = dados.validate() {
        return Ok(HttpResponse::BadRequest().json(serde_json::json!({
            "erro": "Dados inválidos",
            "detalhes": erros
        })));
    }
    
    let mut usuarios = db.lock().unwrap();
    
    // Verificar se email já existe
    if usuarios.values().any(|u| u.email == dados.email) {
        return Ok(HttpResponse::Conflict().json(serde_json::json!({
            "erro": "Email já existe",
            "email": dados.email
        })));
    }
    
    let usuario = Usuario::new(dados.into_inner());
    let id = usuario.id.clone();
    usuarios.insert(id.clone(), usuario);
    
    Ok(HttpResponse::Created().json(serde_json::json!({
        "id": id,
        "mensagem": "Usuário criado com sucesso"
    })))
}

async fn listar_usuarios(
    query: web::Query<UsuarioQuery>,
    db: web::Data<UserDb>,
) -> Result<HttpResponse> {
    let usuarios = db.lock().unwrap();
    let mut usuarios_lista: Vec<&Usuario> = usuarios.values().collect();
    
    // Aplicar filtros
    if let Some(ativo) = query.ativo {
        usuarios_lista.retain(|u| u.ativo == ativo);
    }
    
    if let Some(busca) = &query.busca {
        let busca_lower = busca.to_lowercase();
        usuarios_lista.retain(|u| 
            u.nome.to_lowercase().contains(&busca_lower) ||
            u.email.to_lowercase().contains(&busca_lower)
        );
    }
    
    // Ordenar por data de criação
    usuarios_lista.sort_by(|a, b| b.criado_em.cmp(&a.criado_em));
    
    // Aplicar paginação
    let total = usuarios_lista.len();
    let offset = query.offset.unwrap_or(0);
    let limit = query.limit.unwrap_or(10);
    
    let usuarios_paginados: Vec<&Usuario> = usuarios_lista
        .into_iter()
        .skip(offset)
        .take(limit)
        .collect();
    
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "usuarios": usuarios_paginados,
        "paginacao": {
            "total": total,
            "offset": offset,
            "limit": limit,
            "tem_proxima": offset + limit < total
        }
    })))
}

async fn buscar_usuario(
    path: web::Path<String>,
    db: web::Data<UserDb>,
) -> Result<HttpResponse> {
    let usuarios = db.lock().unwrap();
    let id = path.into_inner();
    
    match usuarios.get(&id) {
        Some(usuario) => Ok(HttpResponse::Ok().json(usuario)),
        None => Ok(HttpResponse::NotFound().json(serde_json::json!({
            "erro": "Usuário não encontrado",
            "id": id
        }))),
    }
}

async fn atualizar_usuario(
    path: web::Path<String>,
    dados: web::Json<AtualizarUsuario>,
    db: web::Data<UserDb>,
) -> Result<HttpResponse> {
    // Validar dados de entrada
    if let Err(erros) = dados.validate() {
        return Ok(HttpResponse::BadRequest().json(serde_json::json!({
            "erro": "Dados inválidos",
            "detalhes": erros
        })));
    }
    
    let mut usuarios = db.lock().unwrap();
    let id = path.into_inner();
    
    match usuarios.get_mut(&id) {
        Some(usuario) => {
            usuario.atualizar(dados.into_inner());
            Ok(HttpResponse::Ok().json(usuario))
        }
        None => Ok(HttpResponse::NotFound().json(serde_json::json!({
            "erro": "Usuário não encontrado",
            "id": id
        }))),
    }
}

async fn deletar_usuario(
    path: web::Path<String>,
    db: web::Data<UserDb>,
) -> Result<HttpResponse> {
    let mut usuarios = db.lock().unwrap();
    let id = path.into_inner();
    
    match usuarios.remove(&id) {
        Some(_) => Ok(HttpResponse::Ok().json(serde_json::json!({
            "mensagem": "Usuário deletado com sucesso"
        }))),
        None => Ok(HttpResponse::NotFound().json(serde_json::json!({
            "erro": "Usuário não encontrado",
            "id": id
        }))),
    }
}

async fn estatisticas_usuarios(db: web::Data<UserDb>) -> Result<HttpResponse> {
    let usuarios = db.lock().unwrap();
    
    let total = usuarios.len();
    let ativos = usuarios.values().filter(|u| u.ativo).count();
    let inativos = total - ativos;
    
    let idade_media = if total > 0 {
        usuarios.values().map(|u| u.idade as f64).sum::<f64>() / total as f64
    } else {
        0.0
    };
    
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "total_usuarios": total,
        "usuarios_ativos": ativos,
        "usuarios_inativos": inativos,
        "idade_media": idade_media,
        "criados_hoje": usuarios.values()
            .filter(|u| u.criado_em.date_naive() == Utc::now().date_naive())
            .count()
    })))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("🚀 API de Usuários iniciando...");
    println!("📚 Endpoints disponíveis:");
    println!("  GET    /api/usuarios           - Listar usuários");
    println!("  POST   /api/usuarios           - Criar usuário");
    println!("  GET    /api/usuarios/{{id}}    - Buscar usuário");
    println!("  PUT    /api/usuarios/{{id}}    - Atualizar usuário");
    println!("  DELETE /api/usuarios/{{id}}    - Deletar usuário");
    println!("  GET    /api/usuarios/stats     - Estatísticas");
    println!("🌐 Acesse: http://localhost:8080");
    
    let db = web::Data::new(UserDb::new(Mutex::new(HashMap::new())));
    
    // Adicionar alguns usuários de exemplo
    {
        let mut usuarios = db.lock().unwrap();
        
        let usuario1 = Usuario::new(CriarUsuario {
            nome: "João Silva".to_string(),
            email: "joao@email.com".to_string(),
            idade: 30,
        });
        
        let usuario2 = Usuario::new(CriarUsuario {
            nome: "Maria Santos".to_string(),
            email: "maria@email.com".to_string(),
            idade: 25,
        });
        
        usuarios.insert(usuario1.id.clone(), usuario1);
        usuarios.insert(usuario2.id.clone(), usuario2);
    }
    
    HttpServer::new(move || {
        App::new()
            .app_data(db.clone())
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
            .wrap(middleware::DefaultHeaders::new()
                .header("X-API-Version", "1.0")
                .header("X-Powered-By", "Rust-Actix"))
            .service(
                web::scope("/api")
                    .service(
                        web::scope("/usuarios")
                            .route("", web::get().to(listar_usuarios))
                            .route("", web::post().to(criar_usuario))
                            .route("/stats", web::get().to(estatisticas_usuarios))
                            .route("/{id}", web::get().to(buscar_usuario))
                            .route("/{id}", web::put().to(atualizar_usuario))
                            .route("/{id}", web::delete().to(deletar_usuario))
                    )
            )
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
