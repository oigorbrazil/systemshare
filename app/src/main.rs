//! App de bandeja do System Share: janela de estado e configuração sobre o motor.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod atualizacao;

use atualizacao::Atualizacao;
use systemshare::engine::{self, Config, Estado, Evento, Papel};
use serde::Serialize;
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, State, WindowEvent};
use tauri_plugin_dialog::DialogExt;

const MAX_LOG: usize = 200;
/// Primeira verificação de atualização logo depois de abrir; depois, a cada 12 horas.
const ATUALIZACAO_ESPERA: Duration = Duration::from_secs(20);
const ATUALIZACAO_INTERVALO: Duration = Duration::from_secs(12 * 60 * 60);

fn agora_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

#[derive(Debug, Clone, Serialize)]
struct LinhaLog {
    quando: u64,
    texto: String,
}

/// O que a janela precisa para se desenhar ao abrir, mesmo tendo perdido eventos.
#[derive(Debug, Clone, Serialize, Default)]
struct Instantaneo {
    rodando: bool,
    estado: Option<Estado>,
    detalhe: String,
    ultima_rodada: Option<u64>,
    ultima_mudanca: Option<u64>,
    par_dispositivo: Option<String>,
    par_endereco: Option<String>,
    log: VecDeque<LinhaLog>,
}

#[derive(Default)]
struct Interno {
    handle: Option<engine::Handle>,
    config: Option<Config>,
    inst: Instantaneo,
}

#[derive(Default)]
struct AppState {
    interno: Arc<Mutex<Interno>>,
    bandeja: Mutex<Option<TrayIcon>>,
    atualizacao: Mutex<Atualizacao>,
}

#[derive(Serialize)]
struct Visao {
    config: Option<Config>,
    instantaneo: Instantaneo,
    ip_local: Option<String>,
    este_pc: EstePc,
    porta_padrao: u16,
    atualizacao: Atualizacao,
}

#[derive(Serialize)]
struct EstePc {
    nome: String,
    sistema: String,
    dispositivo: Option<String>,
}

fn nome_do_pc() -> String {
    std::env::var("COMPUTERNAME")
        .or_else(|_| std::env::var("HOSTNAME"))
        .ok()
        .or_else(|| {
            let out = std::process::Command::new("hostname").output().ok()?;
            Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
        })
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Este PC".into())
}

fn sistema() -> String {
    match std::env::consts::OS {
        "windows" => "Windows".into(),
        "macos" => "macOS".into(),
        "linux" => "Linux".into(),
        other => other.into(),
    }
}

fn arquivo_config(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_config_dir().ok().map(|d| d.join("config.json"))
}

fn carregar_config(app: &AppHandle) -> Option<Config> {
    let text = std::fs::read_to_string(arquivo_config(app)?).ok()?;
    serde_json::from_str(&text).ok()
}

fn salvar_config(app: &AppHandle, cfg: &Config) -> Result<(), String> {
    let path = arquivo_config(app).ok_or("pasta de configuração indisponível")?;
    std::fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
    std::fs::write(&path, serde_json::to_vec_pretty(cfg).unwrap()).map_err(|e| e.to_string())
}

fn texto_bandeja(estado: Option<Estado>) -> &'static str {
    match estado {
        Some(Estado::Sincronizado) => "System Share: sincronizado",
        Some(Estado::Sincronizando) => "System Share: sincronizando…",
        Some(Estado::Aguardando) => "System Share: aguardando o outro PC",
        Some(Estado::SemConexao) => "System Share: sem conexão",
        None => "System Share: parado",
    }
}

fn atualizar_bandeja(app: &AppHandle, estado: Option<Estado>) {
    let st = app.state::<AppState>();
    if let Some(tray) = st.bandeja.lock().unwrap().as_ref() {
        let _ = tray.set_tooltip(Some(texto_bandeja(estado)));
    }
}

/// Recebe os eventos do motor (em threads dele), guarda o instantâneo e repassa à janela.
fn ouvinte(app: AppHandle, interno: Arc<Mutex<Interno>>) -> engine::Emit {
    Arc::new(move |ev: Evento| {
        let mut estado_mudou = None;
        {
            let mut g = interno.lock().unwrap();
            let inst = &mut g.inst;
            match &ev {
                Evento::Estado { estado, detalhe } => {
                    if inst.estado != Some(*estado) {
                        estado_mudou = Some(*estado);
                    }
                    inst.estado = Some(*estado);
                    inst.detalhe = detalhe.clone();
                }
                Evento::Log { texto } => {
                    inst.log.push_front(LinhaLog { quando: agora_ms(), texto: texto.clone() });
                    inst.log.truncate(MAX_LOG);
                }
                Evento::Rodada { stats } => {
                    inst.ultima_rodada = Some(agora_ms());
                    if !engine::stats_vazio(stats) {
                        inst.ultima_mudanca = Some(agora_ms());
                    }
                }
                Evento::Par { dispositivo, endereco } => {
                    inst.par_dispositivo = Some(dispositivo.clone());
                    inst.par_endereco = Some(endereco.clone());
                }
            }
        }
        if let Some(e) = estado_mudou {
            atualizar_bandeja(&app, Some(e));
        }
        let _ = app.emit("systemshare", &ev);
    })
}

fn normalizar(mut cfg: Config) -> Result<Config, String> {
    if cfg.pasta.as_os_str().is_empty() {
        return Err("escolha a pasta".into());
    }
    if let Papel::Cliente { endereco, .. } = &mut cfg.papel {
        let e = endereco.trim().to_string();
        if e.is_empty() {
            return Err("informe o endereço do outro PC".into());
        }
        *endereco = if e.contains(':') { e } else { format!("{e}:{}", engine::PORTA_PADRAO) };
    }
    Ok(cfg)
}

fn iniciar_motor(app: &AppHandle, cfg: Config) -> Result<(), String> {
    let cfg = normalizar(cfg)?;
    let st = app.state::<AppState>();
    let interno = st.interno.clone();
    // Para o motor anterior antes de abrir a porta ou o observador de novo.
    if let Some(h) = interno.lock().unwrap().handle.take() {
        h.parar();
    }
    {
        let mut g = interno.lock().unwrap();
        g.inst = Instantaneo::default();
    }
    let handle = engine::iniciar(cfg.clone(), ouvinte(app.clone(), interno.clone())).map_err(|e| format!("{e:#}"))?;
    let mut g = interno.lock().unwrap();
    g.handle = Some(handle);
    g.config = Some(cfg);
    g.inst.rodando = true;
    Ok(())
}

#[tauri::command]
fn obter_visao(st: State<'_, AppState>) -> Visao {
    let g = st.interno.lock().unwrap();
    let dispositivo = g.config.as_ref().and_then(|c| systemshare::index::Index::load(&c.pasta).ok()).map(|i| i.device);
    Visao {
        config: g.config.clone(),
        instantaneo: g.inst.clone(),
        ip_local: engine::ip_local(),
        este_pc: EstePc { nome: nome_do_pc(), sistema: sistema(), dispositivo },
        porta_padrao: engine::PORTA_PADRAO,
        atualizacao: atualizacao_atual(&st),
    }
}

fn atualizacao_atual(st: &AppState) -> Atualizacao {
    let mut a = st.atualizacao.lock().unwrap().clone();
    a.atual = atualizacao::VERSAO_ATUAL.into();
    a
}

/// Consulta o GitHub, guarda o resultado e avisa a janela.
fn checar_atualizacao(app: &AppHandle) -> Atualizacao {
    let novo = atualizacao::verificar(agora_ms());
    let st = app.state::<AppState>();
    let mut guardado = st.atualizacao.lock().unwrap();
    // Uma falha de rede não apaga o aviso de uma versão nova já encontrada.
    if novo.erro.is_some() && guardado.disponivel {
        guardado.erro = novo.erro.clone();
        guardado.verificado_em = novo.verificado_em;
    } else {
        *guardado = novo;
    }
    let r = guardado.clone();
    drop(guardado);
    let _ = app.emit("systemshare-atualizacao", &r);
    r
}

#[tauri::command]
async fn verificar_atualizacao(app: AppHandle) -> Result<Atualizacao, String> {
    tauri::async_runtime::spawn_blocking(move || checar_atualizacao(&app)).await.map_err(|e| e.to_string())
}

#[tauri::command]
fn abrir_pagina_atualizacao(url: String) -> Result<(), String> {
    if !atualizacao::url_confiavel(&url) {
        return Err("endereço fora do repositório do System Share".into());
    }
    abrir_externo(&url)
}

#[tauri::command]
fn iniciar(app: AppHandle, config: Config) -> Result<(), String> {
    let cfg = normalizar(config)?;
    iniciar_motor(&app, cfg.clone())?;
    salvar_config(&app, &cfg)
}

#[tauri::command]
fn parar(app: AppHandle, st: State<'_, AppState>) {
    let mut g = st.interno.lock().unwrap();
    if let Some(h) = g.handle.take() {
        h.parar();
    }
    g.inst.rodando = false;
    g.inst.estado = None;
    drop(g);
    atualizar_bandeja(&app, None);
}

#[tauri::command]
async fn escolher_pasta(app: AppHandle) -> Option<String> {
    app.dialog().file().blocking_pick_folder().and_then(|p| p.into_path().ok()).map(|p| p.display().to_string())
}

#[tauri::command]
fn abrir_pasta(caminho: String) -> Result<(), String> {
    abrir_externo(&caminho)
}

/// Abre uma pasta no gerenciador de arquivos ou um endereço no navegador padrão.
fn abrir_externo(alvo: &str) -> Result<(), String> {
    let programa = if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    std::process::Command::new(programa).arg(alvo).spawn().map(|_| ()).map_err(|e| e.to_string())
}

#[tauri::command]
fn definir_idioma(app: AppHandle, idioma: String) -> Result<(), String> {
    let st = app.state::<AppState>();
    let menu = menu_bandeja(&app, &idioma).map_err(|e| e.to_string())?;
    if let Some(tray) = st.bandeja.lock().unwrap().as_ref() {
        tray.set_menu(Some(menu)).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn menu_bandeja(app: &AppHandle, idioma: &str) -> tauri::Result<Menu<tauri::Wry>> {
    let (abrir, sair) = if idioma == "en" { ("Open System Share", "Quit") } else { ("Abrir o System Share", "Sair") };
    Menu::with_items(
        app,
        &[&MenuItem::with_id(app, "abrir", abrir, true, None::<&str>)?, &MenuItem::with_id(app, "sair", sair, true, None::<&str>)?],
    )
}

fn mostrar_janela(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![obter_visao, iniciar, parar, escolher_pasta, abrir_pasta, definir_idioma, verificar_atualizacao, abrir_pagina_atualizacao])
        .setup(|app| {
            let handle = app.handle().clone();
            let tray = TrayIconBuilder::with_id("systemshare")
                .icon(tauri::image::Image::from_bytes(include_bytes!("../icons/tray.png"))?)
                .tooltip(texto_bandeja(None))
                .menu(&menu_bandeja(&handle, "pt")?)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, ev| match ev.id().as_ref() {
                    "abrir" => mostrar_janela(app),
                    "sair" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, ev| {
                    if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = ev {
                        mostrar_janela(tray.app_handle());
                    }
                })
                .build(app)?;
            *app.state::<AppState>().bandeja.lock().unwrap() = Some(tray);

            let verificador = handle.clone();
            std::thread::spawn(move || {
                std::thread::sleep(ATUALIZACAO_ESPERA);
                loop {
                    checar_atualizacao(&verificador);
                    std::thread::sleep(ATUALIZACAO_INTERVALO);
                }
            });

            // Já configurado: volta a sincronizar sozinho, escondido na bandeja.
            // Primeira vez: abre a janela para a configuração.
            match carregar_config(&handle) {
                Some(cfg) => {
                    if let Err(err) = iniciar_motor(&handle, cfg.clone()) {
                        let st = app.state::<AppState>();
                        let mut g = st.interno.lock().unwrap();
                        g.config = Some(cfg);
                        g.inst.detalhe = err;
                        drop(g);
                        mostrar_janela(&handle);
                    }
                }
                None => mostrar_janela(&handle),
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            // Fechar a janela só esconde: o System Share continua na bandeja.
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o System Share");
}
