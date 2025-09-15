# 🎨 Módulo 3: Frontend com Yew

**[⬅️ Anterior: Módulo 2 - APIs REST](../modulo-02-apis-rest/README.md)** | **[🏠 Índice Principal](../README.md)** | **[➡️ Próximo: Módulo 4 - WebAssembly](../modulo-04-webassembly/README.md)**

---

## 🎯 **Objetivos de Aprendizagem**

Ao final deste módulo, você será capaz de:
- ✅ Criar componentes frontend com Yew
- ✅ Gerenciar estado e props em componentes
- ✅ Implementar comunicação com APIs
- ✅ Trabalhar com eventos e callbacks
- ✅ Construir interfaces responsivas
- ✅ Integrar com WebAssembly

## 📚 **Conteúdo Teórico**

### **3.1 Framework Yew**

Yew é um framework frontend moderno para Rust que compila para WebAssembly.

#### **Características Principais**
- **⚡ Performance**: Compilação para WASM
- **🔄 Componentes**: Arquitetura baseada em componentes
- **📦 Type Safety**: Segurança de tipos do Rust
- **🌐 Interoperabilidade**: Integração com JavaScript

#### **Estrutura de um Componente**
```rust
use yew::prelude::*;

#[function_component]
fn MeuComponente() -> Html {
    let contador = use_state(|| 0);
    
    let incrementar = {
        let contador = contador.clone();
        Callback::from(move |_| {
            contador.set(*contador + 1);
        })
    };
    
    html! {
        <div>
            <h1>{"Contador: "}{*contador}</h1>
            <button onclick={incrementar}>{"Incrementar"}</button>
        </div>
    }
}
```

### **3.2 Hooks e Estado**

#### **use_state Hook**
```rust
let (valor, setter) = use_state(|| valor_inicial);
```

#### **use_effect Hook**
```rust
use_effect(move || {
    // Efeito colateral
    || {
        // Cleanup
    }
});
```

#### **use_callback Hook**
```rust
let callback = use_callback(
    |deps| {
        // Lógica do callback
    },
    deps,
);
```

### **3.3 Comunicação com APIs**

#### **Fetch API**
```rust
use gloo_net::http::Request;

async fn buscar_dados() -> Result<Vec<Usuario>, String> {
    let response = Request::get("/api/usuarios")
        .send()
        .await
        .map_err(|_| "Erro na requisição")?;
    
    let usuarios: Vec<Usuario> = response
        .json()
        .await
        .map_err(|_| "Erro ao parsear JSON")?;
    
    Ok(usuarios)
}
```

### **3.4 Roteamento**

#### **Yew Router**
```rust
use yew_router::prelude::*;

#[derive(Routable, PartialEq, Clone)]
enum Route {
    #[at("/")]
    Home,
    #[at("/usuarios")]
    Usuarios,
    #[at("/usuarios/:id")]
    Usuario { id: String },
}

fn switch(route: Route) -> Html {
    match route {
        Route::Home => html! { <Home /> },
        Route::Usuarios => html! { <Usuarios /> },
        Route::Usuario { id } => html! { <Usuario id={id} /> },
    }
}
```

## 💻 **Exemplos Práticos**

### **Exemplo 1: Dashboard Interativo**
Ver arquivo: `exemplos/dashboard.rs`

### **Exemplo 2: Lista de Usuários**
Ver arquivo: `exemplos/lista_usuarios.rs`

### **Exemplo 3: Formulário com Validação**
Ver arquivo: `exemplos/formulario.rs`

## 🛠️ **Projeto Prático: Sistema de Gerenciamento**

### **Objetivo**
Criar um sistema completo de gerenciamento com frontend Yew.

### **Funcionalidades**
- ✅ Dashboard com métricas
- ✅ CRUD de usuários
- ✅ Formulários com validação
- ✅ Roteamento entre páginas
- ✅ Comunicação com API
- ✅ Interface responsiva

## 🎯 **Atividades Práticas**

### **Atividade 1: Calculadora WASM**
Crie uma calculadora web usando Yew.

### **Atividade 2: Todo App**
Implemente um aplicativo de tarefas completo.

### **Atividade 3: Chat Interface**
Desenvolva uma interface de chat em tempo real.

---

## 🧭 **Navegação do Curso**

**[⬅️ Anterior: Módulo 2 - APIs REST](../modulo-02-apis-rest/README.md)** | **[🏠 Índice Principal](../README.md)** | **[➡️ Próximo: Módulo 4 - WebAssembly](../modulo-04-webassembly/README.md)**

---

**Desenvolvido com ❤️ para a comunidade Rust brasileira**

*ETEC Bento Quirino - Curso Completo de Rust para Desenvolvimento Web*
