use yew::prelude::*;
use serde::{Deserialize, Serialize};
use web_sys::console;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Metric {
    name: String,
    value: f64,
    change: f64,
    trend: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct User {
    id: u32,
    name: String,
    email: String,
    last_login: String,
    status: String,
}

#[function_component]
pub fn Dashboard() -> Html {
    let metrics = use_state(|| vec![
        Metric {
            name: "Total de Vendas".to_string(),
            value: 125430.50,
            change: 12.5,
            trend: "up".to_string(),
        },
        Metric {
            name: "Usuários Ativos".to_string(),
            value: 2847.0,
            change: 8.2,
            trend: "up".to_string(),
        },
        Metric {
            name: "Taxa de Conversão".to_string(),
            value: 3.45,
            change: -2.1,
            trend: "down".to_string(),
        },
        Metric {
            name: "Receita Média".to_string(),
            value: 89.30,
            change: 5.7,
            trend: "up".to_string(),
        },
    ]);

    let users = use_state(|| vec![
        User {
            id: 1,
            name: "João Silva".to_string(),
            email: "joao@email.com".to_string(),
            last_login: "2 horas atrás".to_string(),
            status: "ativo".to_string(),
        },
        User {
            id: 2,
            name: "Maria Santos".to_string(),
            email: "maria@email.com".to_string(),
            last_login: "1 dia atrás".to_string(),
            status: "ativo".to_string(),
        },
        User {
            id: 3,
            name: "Pedro Costa".to_string(),
            email: "pedro@email.com".to_string(),
            last_login: "3 dias atrás".to_string(),
            status: "inativo".to_string(),
        },
    ]);

    let selected_metric = use_state(|| 0);

    let refresh_data = {
        let metrics = metrics.clone();
        Callback::from(move |_| {
            console::log_1("Atualizando dados...".into());
            // Simular atualização de dados
        })
    };

    html! {
        <div class="dashboard">
            <header class="dashboard-header">
                <h1>{"📊 Dashboard Administrativo"}</h1>
                <button class="refresh-btn" onclick={refresh_data}>
                    {"🔄 Atualizar"}
                </button>
            </header>

            <div class="metrics-grid">
                {for (*metrics).iter().enumerate().map(|(index, metric)| {
                    let is_selected = *selected_metric == index;
                    let selected_metric = selected_metric.clone();
                    
                    let on_click = {
                        let selected_metric = selected_metric.clone();
                        Callback::from(move |_| {
                            selected_metric.set(index);
                        })
                    };

                    html! {
                        <div 
                            class={classes!("metric-card", if is_selected { "selected" } else { "" })}
                            onclick={on_click}
                        >
                            <div class="metric-header">
                                <h3>{&metric.name}</h3>
                                <span class={classes!("trend", &metric.trend)}>
                                    {if metric.trend == "up" { "📈" } else { "📉" }}
                                    {format!("{:.1}%", metric.change)}
                                </span>
                            </div>
                            <div class="metric-value">
                                {if metric.name.contains("Taxa") || metric.name.contains("Conversão") {
                                    format!("{:.2}%", metric.value)
                                } else if metric.name.contains("Vendas") || metric.name.contains("Receita") {
                                    format!("R$ {:.2}", metric.value)
                                } else {
                                    format!("{:.0}", metric.value)
                                }}
                            </div>
                        </div>
                    }
                })}
            </div>

            <div class="dashboard-content">
                <div class="chart-section">
                    <h2>{"📈 Gráfico de Performance"}</h2>
                    <div class="chart-placeholder">
                        {format!("Gráfico para: {}", (*metrics)[*selected_metric].name)}
                    </div>
                </div>

                <div class="users-section">
                    <h2>{"👥 Usuários Recentes"}</h2>
                    <div class="users-list">
                        {for (*users).iter().map(|user| {
                            html! {
                                <div class="user-card">
                                    <div class="user-info">
                                        <div class="user-avatar">
                                            {&user.name.chars().next().unwrap_or('?')}
                                        </div>
                                        <div class="user-details">
                                            <h4>{&user.name}</h4>
                                            <p>{&user.email}</p>
                                            <span class="last-login">{&user.last_login}</span>
                                        </div>
                                    </div>
                                    <div class={classes!("user-status", &user.status)}>
                                        {&user.status}
                                    </div>
                                </div>
                            }
                        })}
                    </div>
                </div>
            </div>

            <div class="quick-actions">
                <h2>{"⚡ Ações Rápidas"}</h2>
                <div class="actions-grid">
                    <button class="action-btn primary">
                        {"➕ Novo Usuário"}
                    </button>
                    <button class="action-btn secondary">
                        {"📊 Relatório"}
                    </button>
                    <button class="action-btn warning">
                        {"⚠️ Alertas"}
                    </button>
                    <button class="action-btn success">
                        {"✅ Aprovar"}
                    </button>
                </div>
            </div>
        </div>
    }
}

#[wasm_bindgen(start)]
pub fn main() {
    wasm_logger::init(wasm_logger::Config::default());
    yew::Renderer::<Dashboard>::new().render();
}
