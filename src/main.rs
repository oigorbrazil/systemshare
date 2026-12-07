//! Espelho: mantém uma pasta igual em dois PCs (Windows, macOS ou Linux).
//!
//!   espelho servir   <pasta> --chave <senha> [--porta 47800]
//!   espelho conectar <pasta> <host:porta> --chave <senha> [--intervalo 60]
//!   espelho status   <pasta>

mod index;
mod protocol;
mod secure;
mod sync;
mod watch;

use anyhow::{Context, Result, bail};
use protocol::{Mode, Msg};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const PORTA_PADRAO: u16 = 47800;
/// Sem avisos, o servidor manda um Ping nesse intervalo para manter a conexão viva.
const PING: Duration = Duration::from_secs(25);

struct Args {
    positional: Vec<String>,
    chave: Option<String>,
    porta: u16,
    intervalo: u64,
}

fn parse_args() -> Result<Args> {
    let mut args = Args { positional: vec![], chave: None, porta: PORTA_PADRAO, intervalo: 60 };
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        match a.as_str() {
            "--chave" => args.chave = Some(it.next().context("--chave precisa de um valor")?),
            "--porta" => args.porta = it.next().context("--porta precisa de um valor")?.parse()?,
            "--intervalo" => args.intervalo = it.next().context("--intervalo precisa de um valor")?.parse()?,
            _ if a.starts_with("--") => bail!("opção desconhecida: {a}"),
            _ => args.positional.push(a),
        }
    }
    Ok(args)
}

fn folder(arg: Option<&String>) -> Result<PathBuf> {
    let p = PathBuf::from(arg.context("informe a pasta")?);
    std::fs::create_dir_all(&p)?;
    let full = p.canonicalize()?;
    // No Windows, canonicalize devolve `\\?\C:\...`; o caminho normal é mais legível.
    Ok(match full.to_str().and_then(|s| s.strip_prefix(r"\\?\")) {
        Some(plain) if !plain.starts_with("UNC") => PathBuf::from(plain),
        _ => full,
    })
}

fn key(args: &Args) -> Result<[u8; 32]> {
    let secret = args.chave.as_deref().context("informe --chave (a mesma senha nos dois PCs)")?;
    if secret.len() < 8 {
        bail!("use uma chave com pelo menos 8 caracteres");
    }
    secure::derive_psk(secret)
}

/// Carrega (ou cria) o índice e grava, para o ID do dispositivo ficar fixo.
fn device_id(root: &Path) -> Result<String> {
    let idx = index::Index::load(root)?;
    idx.save(root)?;
    Ok(idx.device)
}

fn human(bytes: u64) -> String {
    match bytes {
        b if b >= 1 << 30 => format!("{:.1} GB", b as f64 / (1u64 << 30) as f64),
        b if b >= 1 << 20 => format!("{:.1} MB", b as f64 / (1u64 << 20) as f64),
        b if b >= 1 << 10 => format!("{:.1} KB", b as f64 / 1024.0),
        b => format!("{b} B"),
    }
}

fn report(peer: &str, s: &sync::Stats) {
    if s.received + s.sent + s.deleted + s.conflicts + s.skipped == 0 {
        return;
    }
    println!(
        "[{peer}] recebidos {} ({} pela rede, {} reaproveitado), enviados {} ({}), apagados {}, conflitos {}, adiados {}",
        s.received,
        human(s.bytes_received),
        human(s.bytes_reused),
        s.sent,
        human(s.bytes_sent),
        s.deleted,
        s.conflicts,
        s.skipped
    );
}

type Subscribers = Arc<Mutex<Vec<mpsc::Sender<()>>>>;

/// Conexão longa de um cliente: avisa a cada mudança na pasta do servidor.
fn serve_watch(mut conn: sync::Conn, subs: &Subscribers) -> Result<()> {
    let (tx, rx) = mpsc::channel();
    subs.lock().unwrap().push(tx);
    loop {
        let msg = match rx.recv_timeout(PING) {
            Ok(()) => {
                while rx.try_recv().is_ok() {}
                Msg::Changed
            }
            Err(RecvTimeoutError::Timeout) => Msg::Ping,
            Err(RecvTimeoutError::Disconnected) => return Ok(()),
        };
        conn.send(&msg)?;
    }
}

fn serve(root: PathBuf, psk: [u8; 32], port: u16) -> Result<()> {
    let device = device_id(&root)?;
    let listener = TcpListener::bind(("0.0.0.0", port))?;
    let subs: Subscribers = Arc::default();
    // Uma rodada por vez na pasta, mesmo com várias conexões abertas.
    let folder_lock = Arc::new(Mutex::new(()));
    let watcher_subs = subs.clone();
    let _watcher = watch::spawn(root.clone(), move || {
        watcher_subs.lock().unwrap().retain(|s| s.send(()).is_ok());
    })?;
    println!("Espelho servindo {} na porta {port} (observando mudanças)", root.display());

    for stream in listener.incoming() {
        let Ok(stream) = stream else { continue };
        let (root, device, subs, lock) = (root.clone(), device.clone(), subs.clone(), folder_lock.clone());
        std::thread::spawn(move || {
            let peer = stream.peer_addr().map(|a| a.to_string()).unwrap_or_default();
            let result = sync::open(stream, &psk, false, &device, Mode::Sync).and_then(|(mut conn, their, mode)| match mode {
                Mode::Watch => serve_watch(conn, &subs),
                Mode::Sync => {
                    let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());
                    sync::sync_round(&mut conn, &root, &their).map(|stats| report(&peer, &stats))
                }
            });
            if let Err(err) = result {
                eprintln!("[{peer}] {err:#}");
            }
        });
    }
    Ok(())
}

#[derive(Debug)]
enum Trigger {
    Local,
    Remote,
}

/// Mantém aberta a conexão de avisos com o servidor, reconectando se cair.
fn watch_remote(addr: String, psk: [u8; 32], device: String, tx: mpsc::Sender<Trigger>) {
    loop {
        let result = TcpStream::connect(&addr).map_err(anyhow::Error::from).and_then(|stream| {
            let (mut conn, _, _) = sync::open(stream, &psk, true, &device, Mode::Watch)?;
            loop {
                match conn.recv()? {
                    Msg::Changed => {
                        if tx.send(Trigger::Remote).is_err() {
                            return Ok(());
                        }
                    }
                    Msg::Ping => {}
                    other => bail!("mensagem inesperada: {other:?}"),
                }
            }
        });
        if let Err(err) = result {
            eprintln!("avisos do servidor indisponíveis ({err:#}); tentando de novo em 5s");
        }
        std::thread::sleep(Duration::from_secs(5));
    }
}

fn connect(root: PathBuf, psk: [u8; 32], addr: String, interval: u64) -> Result<()> {
    let device = device_id(&root)?;
    let (tx, rx) = mpsc::channel();
    let local_tx = tx.clone();
    let _watcher = watch::spawn(root.clone(), move || {
        let _ = local_tx.send(Trigger::Local);
    })?;
    {
        let (addr, device) = (addr.clone(), device.clone());
        std::thread::spawn(move || watch_remote(addr, psk, device, tx));
    }
    println!(
        "Espelho sincronizando {} com {addr} (na hora, ao detectar mudanças; verificação geral a cada {interval}s)",
        root.display()
    );
    loop {
        let result = TcpStream::connect(&addr)
            .map_err(anyhow::Error::from)
            .and_then(|stream| sync::open(stream, &psk, true, &device, Mode::Sync))
            .and_then(|(mut conn, their, _)| sync::sync_round(&mut conn, &root, &their));
        match result {
            Ok(stats) => report(&addr, &stats),
            Err(err) => eprintln!("rodada falhou: {err:#}"),
        }
        match rx.recv_timeout(Duration::from_secs(interval)) {
            Ok(_) | Err(RecvTimeoutError::Timeout) => while rx.try_recv().is_ok() {},
            Err(RecvTimeoutError::Disconnected) => bail!("observador da pasta parou"),
        }
    }
}

fn status(root: &Path) -> Result<()> {
    let mut idx = index::Index::load(root)?;
    let changed = idx.scan(root)?;
    idx.save(root)?;
    let vivos = idx.files.values().filter(|e| !e.deleted).count();
    let blocos: usize = idx.files.values().map(|e| e.blocks.len()).sum();
    println!("dispositivo: {}", idx.device);
    println!("arquivos: {vivos} em {blocos} pedaços (+{} exclusões registradas)", idx.files.len() - vivos);
    println!("mudanças desde a última rodada: {changed}");
    Ok(())
}

fn main() -> Result<()> {
    let args = parse_args()?;
    match args.positional.first().map(String::as_str) {
        Some("servir") => serve(folder(args.positional.get(1))?, key(&args)?, args.porta),
        Some("conectar") => {
            let root = folder(args.positional.get(1))?;
            let addr = args.positional.get(2).context("informe host:porta do outro PC")?.clone();
            connect(root, key(&args)?, addr, args.intervalo)
        }
        Some("status") => status(&folder(args.positional.get(1))?),
        _ => {
            eprintln!(
                "uso:\n  espelho servir   <pasta> --chave <senha> [--porta {PORTA_PADRAO}]\n  \
                 espelho conectar <pasta> <host:porta> --chave <senha> [--intervalo 60]\n  \
                 espelho status   <pasta>"
            );
            std::process::exit(2);
        }
    }
}
